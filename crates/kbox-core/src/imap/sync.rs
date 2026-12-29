// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use async_imap::types::Flag;
use futures_util::TryStreamExt;
use serde::{Deserialize, Serialize};

use crate::error::{KBoxError, Result};
use crate::imap::client::connect_imap;
use crate::imap::parser::{detect_folder_role, parse_raw_message};
use crate::models::{Account, AccountSecret, Folder, FolderRole};
use crate::storage::MailStore;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncReport {
    pub folders_synced: usize,
    pub messages_added: usize,
}

fn is_priority_role(role: FolderRole) -> bool {
    !matches!(role, FolderRole::Custom)
}

pub async fn sync_account(
    store: MailStore,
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

    let mut folders_to_sync = Vec::new();
    let mut custom_count = 0usize;

    for mbox in remote_boxes {
        let remote_name = mbox.name().to_string();
        let attrs: Vec<String> = mbox
            .attributes()
            .iter()
            .map(|a| format!("{a:?}"))
            .collect();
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

        if is_priority_role(role) {
            folders_to_sync.push(folder);
        } else if custom_count < 10 {
            custom_count += 1;
            folders_to_sync.push(folder);
        }
    }

    let mut messages_added = 0usize;

    for mut folder in folders_to_sync {
        let mailbox = match session.select(&folder.remote_name).await {
            Ok(mb) => mb,
            Err(_) => continue,
        };
        folder.uid_validity = mailbox.uid_validity.unwrap_or(0);
        store.upsert_folder(&folder)?;

        let max_uid = store.max_uid_in_folder(&folder.id)?;
        let search_query = if max_uid > 0 {
            format!("UID {}:*", max_uid + 1)
        } else {
            "ALL".to_string()
        };

        let uid_set = match session.uid_search(&search_query).await {
            Ok(set) => set,
            Err(_) => continue,
        };

        let mut uids: Vec<u32> = uid_set.into_iter().filter(|u| *u > max_uid).collect();
        uids.sort_unstable();
        if uids.len() > max_per_folder as usize {
            uids = uids[uids.len() - max_per_folder as usize..].to_vec();
        }
        if uids.is_empty() {
            continue;
        }

        let seq = uids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");

        let fetch_stream = match session.uid_fetch(&seq, "(UID FLAGS RFC822)").await {
            Ok(s) => s,
            Err(_) => continue,
        };
        let fetches: Vec<_> = fetch_stream
            .try_collect()
            .await
            .map_err(|e| KBoxError::Imap(format!("IMAP FETCH failed: {e}")))?;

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
            if let Ok(detail) =
                parse_raw_message(&account.id, &folder.id, uid, is_read, is_starred, raw)
            {
                let attachments = detail.attachments.clone();
                store.upsert_message(&detail)?;
                if !attachments.is_empty() {
                    store.save_attachments(&attachments)?;
                }
                messages_added += 1;
            }
        }
        store.refresh_folder_counts(&folder.id)?;
    }

    let folders_synced = store.list_folders(&account.id)?.len();
    let _ = session.logout().await;

    Ok(SyncReport {
        folders_synced,
        messages_added,
    })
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
