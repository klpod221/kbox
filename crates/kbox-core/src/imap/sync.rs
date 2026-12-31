// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use async_imap::Session;
use async_imap::types::{Fetch, Flag};
use chrono::{Datelike, Utc};
use futures_util::TryStreamExt;
use mail_parser::{MessageParser, MimeHeaders};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;

use crate::error::{KBoxError, Result};
use crate::imap::client::{ImapStream, connect_imap};
use crate::imap::parser::{detect_folder_role, parse_header_only_message, parse_raw_message};
use crate::models::{Account, AccountSecret, Folder, FolderRole, MessageDetail};
use crate::storage::MailStore;

const IMAP_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Formats an RFC 3501 English date (`DD-Mon-YYYY`) for `SINCE` searches.
/// Returns `None` when `window_days == 0` (meaning all mail).
pub fn format_imap_since_date(window_days: u32) -> Option<String> {
    if window_days == 0 {
        return None;
    }
    let dt = Utc::now() - chrono::Duration::days(i64::from(window_days));
    let month = IMAP_MONTHS[(dt.month() - 1) as usize];
    Some(format!("{:02}-{month}-{:04}", dt.day(), dt.year()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewMessageNotice {
    pub message_id: String,
    pub folder_id: String,
    pub from_name: String,
    pub from_addr: String,
    pub subject: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncReport {
    pub folders_synced: usize,
    pub messages_added: usize,
    pub new_notices: Vec<NewMessageNotice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncProgress {
    pub stage: String,
    pub folder: Option<String>,
    pub current: usize,
    pub total: usize,
}

fn emit_stage(on_progress: &mut (impl FnMut(SyncProgress) + Send), stage: &str) {
    on_progress(SyncProgress {
        stage: stage.to_string(),
        folder: None,
        current: 0,
        total: 0,
    });
}

fn is_noselect(attrs: &[String]) -> bool {
    attrs
        .iter()
        .any(|a| a.eq_ignore_ascii_case("\\noselect") || a.eq_ignore_ascii_case("noselect"))
}

fn store_fetches(
    store: &MailStore,
    account_id: &str,
    folder: &Folder,
    fetches: Vec<Fetch>,
    on_progress: &mut (impl FnMut(SyncProgress) + Send),
) -> Result<(usize, Vec<NewMessageNotice>)> {
    let total = fetches.len();
    let mut added = 0usize;
    let mut notices = Vec::new();
    for (idx, fetch) in fetches.into_iter().enumerate() {
        on_progress(SyncProgress {
            stage: "Syncing".to_string(),
            folder: Some(folder.display_name.clone()),
            current: idx + 1,
            total,
        });

        let Some(uid) = fetch.uid else {
            continue;
        };
        let Some(raw) = fetch.body() else {
            continue;
        };
        let existed = store.has_message(&folder.id, uid).unwrap_or(false);
        let mut is_read = false;
        let mut is_starred = false;
        for flag in fetch.flags() {
            match flag {
                Flag::Seen => is_read = true,
                Flag::Flagged => is_starred = true,
                _ => {}
            }
        }
        if let Ok(mut detail) =
            parse_raw_message(account_id, &folder.id, uid, is_read, is_starred, raw)
        {
            if !existed
                && let Ok(Some(target_folder_id)) = store.apply_rules_to_message(&mut detail)
            {
                detail.folder_id = target_folder_id;
            }
            let attachments = detail.attachments.clone();
            store.upsert_message(&detail)?;
            if !attachments.is_empty() {
                store.save_attachments(&attachments)?;
            }
            // Harvest contacts for recipient autocomplete.
            let _ = store.upsert_contact(&detail.from_addr, &detail.from_name, 1, detail.date_unix);
            for addr in &detail.to {
                let _ = store.upsert_contact(&addr.address, &addr.name, 1, detail.date_unix);
            }
            for addr in &detail.cc {
                let _ = store.upsert_contact(&addr.address, &addr.name, 1, detail.date_unix);
            }
            if !existed {
                added += 1;
                if !is_read {
                    notices.push(NewMessageNotice {
                        message_id: detail.id.clone(),
                        folder_id: detail.folder_id.clone(),
                        from_name: detail.from_name,
                        from_addr: detail.from_addr,
                        subject: detail.subject,
                    });
                }
            }
        }
    }
    store.refresh_folder_counts(&folder.id)?;
    Ok((added, notices))
}

async fn sync_single_folder(
    session: &mut Session<ImapStream>,
    store: &mut MailStore,
    account_id: &str,
    folder: &mut Folder,
    max_messages: u32,
    on_progress: &mut (impl FnMut(SyncProgress) + Send),
) -> Result<(usize, Vec<NewMessageNotice>)> {
    on_progress(SyncProgress {
        stage: "Opening".to_string(),
        folder: Some(folder.display_name.clone()),
        current: 0,
        total: 0,
    });

    let mailbox = match session.select(&folder.remote_name).await {
        Ok(mb) => mb,
        Err(_) => return Ok((0, Vec::new())),
    };
    folder.uid_validity = mailbox.uid_validity.unwrap_or(0);
    store.update_folder_uid_validity(&folder.id, folder.uid_validity)?;
    store.refresh_folder_counts(&folder.id)?;

    let max_uid = store.max_uid_in_folder(&folder.id)?;
    let fetch_items = "(UID FLAGS BODY.PEEK[])";

    on_progress(SyncProgress {
        stage: "Fetching".to_string(),
        folder: Some(folder.display_name.clone()),
        current: 0,
        total: 0,
    });

    let fetches: Vec<Fetch> = if max_uid == 0 {
        let exists = mailbox.exists;
        if exists == 0 {
            return Ok((0, Vec::new()));
        }
        let start = exists.saturating_sub(max_messages.saturating_sub(1)).max(1);
        let range = format!("{start}:{exists}");
        let stream = session
            .fetch(&range, fetch_items)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP FETCH failed: {e}")))?;
        stream
            .try_collect()
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP FETCH collect failed: {e}")))?
    } else {
        let search_query = format!("UID {}:*", max_uid + 1);
        let uid_set = match session.uid_search(&search_query).await {
            Ok(set) => set,
            Err(_) => return Ok((0, Vec::new())),
        };
        let mut uids: Vec<u32> = uid_set.into_iter().filter(|u| *u > max_uid).collect();
        uids.sort_unstable();
        if uids.len() > max_messages as usize {
            uids = uids[uids.len() - max_messages as usize..].to_vec();
        }
        if uids.is_empty() {
            return Ok((0, Vec::new()));
        }
        let seq = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let stream = session
            .uid_fetch(&seq, fetch_items)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP UID FETCH failed: {e}")))?;
        stream
            .try_collect()
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP UID FETCH collect failed: {e}")))?
    };

    store_fetches(store, account_id, folder, fetches, on_progress)
}

/// Lists all selectable folders immediately and syncs `Inbox`, reporting progress via callback.
pub async fn sync_account_with_progress<F>(
    mut store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    max_per_folder: u32,
    mut on_progress: F,
) -> Result<SyncReport>
where
    F: FnMut(SyncProgress) + Send,
{
    emit_stage(&mut on_progress, "Connecting...");
    let mut session = connect_imap(account, secret).await?;

    emit_stage(&mut on_progress, "Listing folders...");
    let list_stream = session
        .list(Some(""), Some("*"))
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP LIST failed: {e}")))?;
    let remote_boxes: Vec<_> = list_stream
        .try_collect()
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP LIST collect failed: {e}")))?;

    let mut inbox_folder: Option<Folder> = None;

    for mbox in remote_boxes {
        let remote_name = mbox.name().to_string();
        let attrs: Vec<String> = mbox
            .attributes()
            .iter()
            .map(|a| format!("{a:?}"))
            .collect();
        if is_noselect(&attrs) {
            continue;
        }
        let role = detect_folder_role(&remote_name, &attrs);
        let folder_id = format!("{}:{}", account.id, remote_name);
        let display_name = remote_name
            .rsplit(['/', '.'])
            .next()
            .unwrap_or(&remote_name)
            .to_string();

        let folder = Folder {
            id: folder_id,
            account_id: account.id.clone(),
            remote_name,
            display_name,
            role,
            uid_validity: 0,
            unread_count: 0,
            total_count: 0,
        };
        store.upsert_folder_discovered(&folder)?;

        if role == FolderRole::Inbox && inbox_folder.is_none() {
            inbox_folder = Some(folder);
        }
    }

    let mut messages_added = 0usize;
    let mut new_notices = Vec::new();
    if let Some(mut inbox) = inbox_folder {
        let (added, notices) = sync_single_folder(
            &mut session,
            &mut store,
            &account.id,
            &mut inbox,
            max_per_folder,
            &mut on_progress,
        )
        .await?;
        messages_added = added;
        new_notices = notices;
    }

    let folders_synced = store.list_folders(&account.id)?.len();
    let _ = session.logout().await;

    Ok(SyncReport {
        folders_synced,
        messages_added,
        new_notices,
    })
}

/// Fast incremental sync for `INBOX` only (skips `IMAP LIST`), used on real-time IDLE wake-ups.
pub async fn sync_inbox_new_messages(
    mut store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    inbox_folder_id: &str,
    max_messages: u32,
) -> Result<(usize, Vec<NewMessageNotice>)> {
    let mut folder = store
        .list_folders(&account.id)?
        .into_iter()
        .find(|f| f.id == inbox_folder_id)
        .ok_or_else(|| KBoxError::NotFound(format!("folder {inbox_folder_id}")))?;

    let mut session = connect_imap(account, secret).await?;
    let mut noop = |_| {};
    let result = sync_single_folder(
        &mut session,
        &mut store,
        &account.id,
        &mut folder,
        max_messages,
        &mut noop,
    )
    .await?;
    let _ = session.logout().await;
    Ok(result)
}

/// Syncs a single folder on demand, reporting progress via callback.
pub async fn sync_folder_with_progress<F>(
    mut store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    folder_id: &str,
    max_messages: u32,
    mut on_progress: F,
) -> Result<usize>
where
    F: FnMut(SyncProgress) + Send,
{
    let mut folder = store
        .list_folders(&account.id)?
        .into_iter()
        .find(|f| f.id == folder_id)
        .ok_or_else(|| KBoxError::NotFound(format!("folder {folder_id}")))?;

    emit_stage(&mut on_progress, "Connecting...");
    let mut session = connect_imap(account, secret).await?;
    let (added, _) = sync_single_folder(
        &mut session,
        &mut store,
        &account.id,
        &mut folder,
        max_messages,
        &mut on_progress,
    )
    .await?;
    let _ = session.logout().await;
    Ok(added)
}

/// Fetches a batch of older messages with UIDs strictly less than the current minimum UID in SQLite.
/// Uses lightweight header-only fetch (`BODY.PEEK[HEADER]`) so backfilling thousands of emails stays fast.
/// Returns `(messages_added, has_more_older)`.
pub async fn backfill_folder_headers_with_progress<F>(
    store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    folder_id: &str,
    window_days: u32,
    batch_size: u32,
    mut on_progress: F,
) -> Result<(usize, bool)>
where
    F: FnMut(SyncProgress) + Send,
{
    let folder = store
        .list_folders(&account.id)?
        .into_iter()
        .find(|f| f.id == folder_id)
        .ok_or_else(|| KBoxError::NotFound(format!("folder {folder_id}")))?;

    let Some(min_uid) = store.min_uid_in_folder(folder_id)? else {
        return Ok((0, false));
    };
    if min_uid <= 1 {
        return Ok((0, false));
    }

    emit_stage(&mut on_progress, "Connecting...");
    let mut session = connect_imap(account, secret).await?;
    on_progress(SyncProgress {
        stage: "Indexing headers".to_string(),
        folder: Some(folder.display_name.clone()),
        current: 0,
        total: 0,
    });

    if session.select(&folder.remote_name).await.is_err() {
        let _ = session.logout().await;
        return Ok((0, false));
    }

    let search_query = match format_imap_since_date(window_days) {
        Some(since) => format!("UID 1:{} SINCE {since}", min_uid - 1),
        None => format!("UID 1:{}", min_uid - 1),
    };
    let uid_set = match session.uid_search(&search_query).await {
        Ok(set) => set,
        Err(_) => {
            let _ = session.logout().await;
            return Ok((0, false));
        }
    };

    let mut uids: Vec<u32> = uid_set.into_iter().filter(|u| *u < min_uid).collect();
    uids.sort_unstable();
    let has_more = uids.len() > batch_size as usize;
    if uids.len() > batch_size as usize {
        uids = uids[uids.len() - batch_size as usize..].to_vec();
    }
    if uids.is_empty() {
        let _ = session.logout().await;
        return Ok((0, false));
    }

    let seq = uids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let stream = session
        .uid_fetch(&seq, "(UID FLAGS BODY.PEEK[HEADER])")
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP header fetch failed: {e}")))?;
    let fetches: Vec<Fetch> = stream
        .try_collect()
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP header fetch collect failed: {e}")))?;

    let total = fetches.len();
    let mut added = 0usize;
    for (idx, fetch) in fetches.into_iter().enumerate() {
        on_progress(SyncProgress {
            stage: "Indexing".to_string(),
            folder: Some(folder.display_name.clone()),
            current: idx + 1,
            total,
        });
        let Some(uid) = fetch.uid else {
            continue;
        };
        let Some(raw_headers) = fetch.header().or_else(|| fetch.body()) else {
            continue;
        };
        if store.has_message(&folder.id, uid).unwrap_or(false) {
            continue;
        }
        let mut is_read = false;
        let mut is_starred = false;
        for flag in fetch.flags() {
            match flag {
                Flag::Seen => is_read = true,
                Flag::Flagged => is_starred = true,
                _ => {}
            }
        }
        if let Ok(detail) =
            parse_header_only_message(&account.id, &folder.id, uid, is_read, is_starred, raw_headers)
        {
            store.upsert_message_header(&detail)?;
            let _ = store.upsert_contact(&detail.from_addr, &detail.from_name, 1, detail.date_unix);
            for addr in &detail.to {
                let _ = store.upsert_contact(&addr.address, &addr.name, 1, detail.date_unix);
            }
            for addr in &detail.cc {
                let _ = store.upsert_contact(&addr.address, &addr.name, 1, detail.date_unix);
            }
            added += 1;
        }
    }
    store.refresh_folder_counts(&folder.id)?;
    let _ = session.logout().await;
    Ok((added, has_more))
}

/// Downloads the full RFC5322 body and attachments for a header-only message on demand.
pub async fn fetch_message_body(
    store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    message_id: &str,
) -> Result<Option<MessageDetail>> {
    let Some((_acc_id, folder_id, remote_name, uid)) =
        store.get_message_imap_location(message_id)?
    else {
        return Ok(None);
    };

    let detail = timeout(Duration::from_secs(20), async {
        let mut session = connect_imap(account, secret).await?;
        session
            .select(&remote_name)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP SELECT failed: {e}")))?;
        let stream = session
            .uid_fetch(uid.to_string(), "(UID FLAGS BODY.PEEK[])")
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP body fetch failed: {e}")))?;
        let fetches: Vec<Fetch> = stream
            .try_collect()
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP body fetch collect failed: {e}")))?;
        let _ = session.logout().await;

        let Some(fetch) = fetches.into_iter().next() else {
            return Ok(None);
        };
        let Some(raw) = fetch.body() else {
            return Ok(None);
        };
        let mut is_read = false;
        let mut is_starred = false;
        for flag in fetch.flags() {
            match flag {
                Flag::Seen => is_read = true,
                Flag::Flagged => is_starred = true,
                _ => {}
            }
        }
        let parsed = parse_raw_message(&account.id, &folder_id, uid, is_read, is_starred, raw)?;
        Ok::<Option<MessageDetail>, KBoxError>(Some(parsed))
    })
    .await
    .map_err(|_| KBoxError::Imap("IMAP body fetch timed out".to_string()))??;

    if let Some(ref d) = detail {
        store.upsert_message(d)?;
        if !d.attachments.is_empty() {
            store.save_attachments(&d.attachments)?;
        }
    }
    Ok(detail)
}

/// Fetches a single attachment's filename, MIME type, and raw bytes directly from IMAP.
pub async fn fetch_attachment_bytes(
    account: &Account,
    secret: &AccountSecret,
    remote_name: &str,
    uid: u32,
    attachment_index: usize,
) -> Result<(String, String, Vec<u8>)> {
    timeout(Duration::from_secs(20), async {
        let mut session = connect_imap(account, secret).await?;
        session
            .select(remote_name)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP SELECT failed: {e}")))?;
        let stream = session
            .uid_fetch(uid.to_string(), "(UID BODY.PEEK[])")
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP attachment fetch failed: {e}")))?;
        let fetches: Vec<Fetch> = stream
            .try_collect()
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP attachment collect failed: {e}")))?;
        let _ = session.logout().await;

        let fetch = fetches
            .into_iter()
            .next()
            .ok_or_else(|| KBoxError::NotFound("message not found on IMAP server".to_string()))?;
        let raw = fetch
            .body()
            .ok_or_else(|| KBoxError::NotFound("empty message body from IMAP".to_string()))?;
        let parsed = MessageParser::default()
            .parse(raw)
            .ok_or_else(|| KBoxError::Imap("failed to parse message for attachment".to_string()))?;
        let att = parsed
            .attachments()
            .nth(attachment_index)
            .ok_or_else(|| KBoxError::NotFound("attachment not found in message".to_string()))?;
        let filename = att
            .attachment_name()
            .unwrap_or("attachment")
            .to_string();
        let content_type = att
            .content_type()
            .map(|ct| match ct.subtype() {
                Some(sub) => format!("{}/{sub}", ct.ctype()),
                None => ct.ctype().to_string(),
            })
            .unwrap_or_else(|| "application/octet-stream".to_string());
        Ok((filename, content_type, att.contents().to_vec()))
    })
    .await
    .map_err(|_| KBoxError::Imap("IMAP attachment fetch timed out".to_string()))?
}

pub async fn imap_set_flags(
    account: &Account,
    secret: &AccountSecret,
    remote_folder: &str,
    uids: &[u32],
    is_read: Option<bool>,
    is_starred: Option<bool>,
) -> Result<()> {
    if uids.is_empty() || (is_read.is_none() && is_starred.is_none()) {
        return Ok(());
    }
    timeout(Duration::from_secs(20), async {
        let mut session = connect_imap(account, secret).await?;
        session
            .select(remote_folder)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP SELECT failed: {e}")))?;
        let seq = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");

        if let Some(read) = is_read {
            let cmd = if read {
                "+FLAGS.SILENT (\\Seen)"
            } else {
                "-FLAGS.SILENT (\\Seen)"
            };
            let stream = session
                .uid_store(&seq, cmd)
                .await
                .map_err(|e| KBoxError::Imap(format!("IMAP STORE \\Seen failed: {e}")))?;
            let _: Vec<_> = stream.try_collect().await.unwrap_or_default();
        }
        if let Some(starred) = is_starred {
            let cmd = if starred {
                "+FLAGS.SILENT (\\Flagged)"
            } else {
                "-FLAGS.SILENT (\\Flagged)"
            };
            let stream = session
                .uid_store(&seq, cmd)
                .await
                .map_err(|e| KBoxError::Imap(format!("IMAP STORE \\Flagged failed: {e}")))?;
            let _: Vec<_> = stream.try_collect().await.unwrap_or_default();
        }
        let _ = session.logout().await;
        Ok(())
    })
    .await
    .map_err(|_| KBoxError::Imap("IMAP flag update timed out".to_string()))?
}

pub async fn imap_move_messages(
    account: &Account,
    secret: &AccountSecret,
    remote_folder: &str,
    uids: &[u32],
    target_remote_folder: &str,
) -> Result<()> {
    if uids.is_empty() || remote_folder == target_remote_folder {
        return Ok(());
    }
    timeout(Duration::from_secs(20), async {
        let mut session = connect_imap(account, secret).await?;
        session
            .select(remote_folder)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP SELECT failed: {e}")))?;
        let seq = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");

        session
            .uid_copy(&seq, target_remote_folder)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP COPY failed: {e}")))?;
        let stream = session
            .uid_store(&seq, "+FLAGS.SILENT (\\Deleted)")
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP STORE \\Deleted failed: {e}")))?;
        let _: Vec<_> = stream.try_collect().await.unwrap_or_default();
        let _ = session.expunge().await;
        let _ = session.logout().await;
        Ok(())
    })
    .await
    .map_err(|_| KBoxError::Imap("IMAP move timed out".to_string()))?
}

pub async fn imap_delete_messages(
    account: &Account,
    secret: &AccountSecret,
    remote_folder: &str,
    uids: &[u32],
    trash_folder: Option<&str>,
) -> Result<()> {
    if let Some(trash) = trash_folder
        && trash != remote_folder
    {
        return imap_move_messages(account, secret, remote_folder, uids, trash).await;
    }
    if uids.is_empty() {
        return Ok(());
    }
    timeout(Duration::from_secs(20), async {
        let mut session = connect_imap(account, secret).await?;
        session
            .select(remote_folder)
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP SELECT failed: {e}")))?;
        let seq = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let stream = session
            .uid_store(&seq, "+FLAGS.SILENT (\\Deleted)")
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP STORE \\Deleted failed: {e}")))?;
        let _: Vec<_> = stream.try_collect().await.unwrap_or_default();
        let _ = session.expunge().await;
        let _ = session.logout().await;
        Ok(())
    })
    .await
    .map_err(|_| KBoxError::Imap("IMAP delete timed out".to_string()))?
}

pub async fn append_to_sent(
    account: &Account,
    secret: &AccountSecret,
    sent_remote_name: &str,
    raw_rfc822: &[u8],
) -> Result<()> {
    let mut session = connect_imap(account, secret).await?;
    session
        .append(sent_remote_name, Some("(\\Seen)"), None, raw_rfc822)
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP APPEND to {sent_remote_name} failed: {e}")))?;
    let _ = session.logout().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_imap_since_date_handles_zero_and_days() {
        assert_eq!(format_imap_since_date(0), None);
        let formatted = format_imap_since_date(30).unwrap();
        assert_eq!(formatted.len(), 11);
        assert!(IMAP_MONTHS.iter().any(|m| formatted.contains(m)));
    }
}
