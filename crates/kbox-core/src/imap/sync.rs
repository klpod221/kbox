// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use async_imap::Session;
use async_imap::types::{Fetch, Flag};
use futures_util::TryStreamExt;
use serde::{Deserialize, Serialize};

use crate::error::{KBoxError, Result};
use crate::imap::client::{ImapStream, connect_imap};
use crate::imap::parser::{detect_folder_role, parse_raw_message};
use crate::models::{Account, AccountSecret, Folder, FolderRole};
use crate::storage::MailStore;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncReport {
    pub folders_synced: usize,
    pub messages_added: usize,
}

fn is_noselect(attrs: &[String]) -> bool {
    attrs
        .iter()
        .any(|a| a.eq_ignore_ascii_case("\\noselect") || a.eq_ignore_ascii_case("noselect"))
}

fn store_fetches(
    store: &MailStore,
    account_id: &str,
    folder_id: &str,
    fetches: Vec<Fetch>,
) -> Result<usize> {
    let mut added = 0usize;
    for fetch in fetches {
        let Some(uid) = fetch.uid else {
            continue;
        };
        let Some(raw) = fetch.body() else {
            continue;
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
        if let Ok(detail) = parse_raw_message(account_id, folder_id, uid, is_read, is_starred, raw)
        {
            let attachments = detail.attachments.clone();
            store.upsert_message(&detail)?;
            if !attachments.is_empty() {
                store.save_attachments(&attachments)?;
            }
            added += 1;
        }
    }
    store.refresh_folder_counts(folder_id)?;
    Ok(added)
}

async fn sync_single_folder(
    session: &mut Session<ImapStream>,
    store: &mut MailStore,
    account_id: &str,
    folder: &mut Folder,
    max_messages: u32,
) -> Result<usize> {
    let mailbox = match session.select(&folder.remote_name).await {
        Ok(mb) => mb,
        Err(_) => return Ok(0),
    };
    folder.uid_validity = mailbox.uid_validity.unwrap_or(0);
    store.upsert_folder(folder)?;

    let max_uid = store.max_uid_in_folder(&folder.id)?;
    let fetch_items = "(UID FLAGS BODY.PEEK[])";

    let fetches: Vec<Fetch> = if max_uid == 0 {
        let exists = mailbox.exists;
        if exists == 0 {
            return Ok(0);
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
            Err(_) => return Ok(0),
        };
        let mut uids: Vec<u32> = uid_set.into_iter().filter(|u| *u > max_uid).collect();
        uids.sort_unstable();
        if uids.len() > max_messages as usize {
            uids = uids[uids.len() - max_messages as usize..].to_vec();
        }
        if uids.is_empty() {
            return Ok(0);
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

    store_fetches(store, account_id, &folder.id, fetches)
}

/// Lists all selectable folders immediately and syncs `Inbox` so initial sync stays fast.
pub async fn sync_account(
    mut store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    max_per_folder: u32,
) -> Result<SyncReport> {
    let mut session = connect_imap(account, secret).await?;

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
        store.upsert_folder(&folder)?;

        if role == FolderRole::Inbox && inbox_folder.is_none() {
            inbox_folder = Some(folder);
        }
    }

    let mut messages_added = 0usize;
    if let Some(mut inbox) = inbox_folder {
        messages_added =
            sync_single_folder(&mut session, &mut store, &account.id, &mut inbox, max_per_folder)
                .await?;
    }

    let folders_synced = store.list_folders(&account.id)?.len();
    let _ = session.logout().await;

    Ok(SyncReport {
        folders_synced,
        messages_added,
    })
}

/// Syncs a single folder on demand (e.g. when the user clicks Sent, Drafts, or a custom folder).
pub async fn sync_folder(
    mut store: MailStore,
    account: &Account,
    secret: &AccountSecret,
    folder_id: &str,
    max_messages: u32,
) -> Result<usize> {
    let mut folder = store
        .list_folders(&account.id)?
        .into_iter()
        .find(|f| f.id == folder_id)
        .ok_or_else(|| KBoxError::NotFound(format!("folder {folder_id}")))?;

    let mut session = connect_imap(account, secret).await?;
    let added =
        sync_single_folder(&mut session, &mut store, &account.id, &mut folder, max_messages)
            .await?;
    let _ = session.logout().await;
    Ok(added)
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
