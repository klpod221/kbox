// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;

use kbox_core::imap::{
    fetch_message_body as core_fetch_message_body, imap_delete_messages, imap_move_messages,
    imap_set_flags,
};
use kbox_core::models::{FolderRole, MessageDetail, MessageSummary, SearchQuery};
use kbox_core::sanitize::{SanitizedHtml, sanitize_email_html};
use tauri::{AppHandle, Manager, State};

use crate::state::AppState;

fn group_targets_by_folder(targets: Vec<(String, String, u32)>) -> HashMap<(String, String), Vec<u32>> {
    let mut grouped: HashMap<(String, String), Vec<u32>> = HashMap::new();
    for (account_id, remote_folder, uid) in targets {
        grouped
            .entry((account_id, remote_folder))
            .or_default()
            .push(uid);
    }
    grouped
}

#[tauri::command]
pub fn list_messages(
    state: State<'_, AppState>,
    folder_id: String,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<Vec<MessageSummary>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .list_messages(&folder_id, limit.unwrap_or(100), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_message(
    state: State<'_, AppState>,
    message_id: String,
) -> Result<Option<MessageDetail>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.get_message(&message_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_message_body(
    state: State<'_, AppState>,
    message_id: String,
) -> Result<Option<MessageDetail>, String> {
    let account = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let Some((account_id, _, _, _)) = store
            .get_message_imap_location(&message_id)
            .map_err(|e| e.to_string())?
        else {
            return Ok(None);
        };
        store
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?
    };

    let secret = state.ensure_fresh_secret(&account).await?;
    let sync_store =
        kbox_core::storage::MailStore::open(state.db_path()).map_err(|e| e.to_string())?;
    core_fetch_message_body(sync_store, &account, &secret, &message_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_messages(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> Result<Vec<MessageSummary>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.search_messages(&query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_message_flags(
    app: AppHandle,
    state: State<'_, AppState>,
    message_ids: Vec<String>,
    is_read: Option<bool>,
    is_starred: Option<bool>,
) -> Result<(), String> {
    let targets = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let targets = store
            .get_messages_imap_targets(&message_ids)
            .map_err(|e| e.to_string())?;
        store
            .set_message_flags(&message_ids, is_read, is_starred)
            .map_err(|e| e.to_string())?;
        targets
    };

    if !targets.is_empty() {
        let grouped = group_targets_by_folder(targets);
        let app_handle = app.clone();
        tauri::async_runtime::spawn(async move {
            for ((account_id, remote_folder), uids) in grouped {
                let account = {
                    let state = app_handle.state::<AppState>();
                    let Ok(store) = state.store.lock() else {
                        continue;
                    };
                    store
                        .list_accounts()
                        .ok()
                        .and_then(|list| list.into_iter().find(|a| a.id == account_id))
                };
                let Some(account) = account else {
                    continue;
                };
                let secret = {
                    let state = app_handle.state::<AppState>();
                    state.ensure_fresh_secret(&account).await.ok()
                };
                if let Some(secret) = secret {
                    let _ = imap_set_flags(&account, &secret, &remote_folder, &uids, is_read, is_starred).await;
                }
            }
        });
    }

    Ok(())
}

#[tauri::command]
pub fn sanitize_html(raw_html: String, allow_remote_images: bool) -> SanitizedHtml {
    sanitize_email_html(&raw_html, allow_remote_images)
}

#[tauri::command]
pub fn delete_messages(
    app: AppHandle,
    state: State<'_, AppState>,
    message_ids: Vec<String>,
) -> Result<(), String> {
    let targets = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let targets = store
            .get_messages_imap_targets(&message_ids)
            .map_err(|e| e.to_string())?;
        store
            .delete_messages(&message_ids)
            .map_err(|e| e.to_string())?;
        targets
    };

    if !targets.is_empty() {
        let grouped = group_targets_by_folder(targets);
        let app_handle = app.clone();
        tauri::async_runtime::spawn(async move {
            for ((account_id, remote_folder), uids) in grouped {
                let (account, trash_name) = {
                    let state = app_handle.state::<AppState>();
                    let Ok(store) = state.store.lock() else {
                        continue;
                    };
                    let account = store
                        .list_accounts()
                        .ok()
                        .and_then(|list| list.into_iter().find(|a| a.id == account_id));
                    let trash = store
                        .list_folders(&account_id)
                        .ok()
                        .and_then(|folders| {
                            folders
                                .into_iter()
                                .find(|f| f.role == FolderRole::Trash)
                                .map(|f| f.remote_name)
                        });
                    (account, trash)
                };
                let Some(account) = account else {
                    continue;
                };
                let secret = {
                    let state = app_handle.state::<AppState>();
                    state.ensure_fresh_secret(&account).await.ok()
                };
                if let Some(secret) = secret {
                    let _ = imap_delete_messages(
                        &account,
                        &secret,
                        &remote_folder,
                        &uids,
                        trash_name.as_deref(),
                    )
                    .await;
                }
            }
        });
    }

    Ok(())
}

#[tauri::command]
pub fn move_messages(
    app: AppHandle,
    state: State<'_, AppState>,
    message_ids: Vec<String>,
    target_folder_id: String,
) -> Result<(), String> {
    let (targets, target_remote_name) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let targets = store
            .get_messages_imap_targets(&message_ids)
            .map_err(|e| e.to_string())?;
        let target_remote = targets
            .first()
            .and_then(|(acc_id, _, _)| {
                store
                    .list_folders(acc_id)
                    .ok()
                    .and_then(|list| {
                        list.into_iter()
                            .find(|f| f.id == target_folder_id)
                            .map(|f| f.remote_name)
                    })
            });
        store
            .move_messages(&message_ids, &target_folder_id)
            .map_err(|e| e.to_string())?;
        (targets, target_remote)
    };

    if !targets.is_empty()
        && let Some(target_remote) = target_remote_name
    {
        let grouped = group_targets_by_folder(targets);
        let app_handle = app.clone();
        tauri::async_runtime::spawn(async move {
            for ((account_id, remote_folder), uids) in grouped {
                let account = {
                    let state = app_handle.state::<AppState>();
                    let Ok(store) = state.store.lock() else {
                        continue;
                    };
                    store
                        .list_accounts()
                        .ok()
                        .and_then(|list| list.into_iter().find(|a| a.id == account_id))
                };
                let Some(account) = account else {
                    continue;
                };
                let secret = {
                    let state = app_handle.state::<AppState>();
                    state.ensure_fresh_secret(&account).await.ok()
                };
                if let Some(secret) = secret {
                    let _ = imap_move_messages(
                        &account,
                        &secret,
                        &remote_folder,
                        &uids,
                        &target_remote,
                    )
                    .await;
                }
            }
        });
    }

    Ok(())
}
