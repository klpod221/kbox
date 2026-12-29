// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::time::Duration;

use kbox_core::imap::{
    NewMessageNotice, backfill_folder_headers_with_progress, sync_account_with_progress,
    wait_for_inbox_activity,
};
use kbox_core::models::FolderRole;
use kbox_core::storage::MailStore;
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::state::AppState;

const IDLE_RENEW_DURATION: Duration = Duration::from_secs(14 * 60);
const ACCOUNT_SCAN_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize)]
pub struct AccountSyncedEvent {
    pub account_id: String,
    pub messages_added: usize,
}

/// Sends a native OS notification summarizing newly arrived unread messages.
pub fn send_new_mail_notification(
    app: &AppHandle,
    account_email: &str,
    multi_account: bool,
    notices: &[NewMessageNotice],
) {
    if notices.is_empty() {
        return;
    }
    let enabled = app
        .try_state::<AppState>()
        .and_then(|state| {
            let store = state.store.lock().ok()?;
            store.get_setting("notifications_enabled").ok().flatten()
        })
        .map(|v| v != "false")
        .unwrap_or(true);
    if !enabled {
        return;
    }

    let (title, body) = if notices.len() == 1 {
        let first = &notices[0];
        let sender = if !first.from_name.trim().is_empty() {
            first.from_name.trim()
        } else {
            first.from_addr.trim()
        };
        let subj = if first.subject.trim().is_empty() {
            "(No subject)"
        } else {
            first.subject.trim()
        };
        let body = if multi_account {
            format!("{subj} · {account_email}")
        } else {
            subj.to_string()
        };
        (sender.to_string(), body)
    } else {
        let first = &notices[0];
        let sender = if !first.from_name.trim().is_empty() {
            first.from_name.trim()
        } else {
            first.from_addr.trim()
        };
        let subj = if first.subject.trim().is_empty() {
            "(No subject)"
        } else {
            first.subject.trim()
        };
        (
            format!("KBox — {} new messages", notices.len()),
            format!("{sender}: {subj}"),
        )
    };

    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        eprintln!("[kbox] failed to show OS notification: {err}");
    }
}

/// Spawns the background mail monitor that tracks every connected account using
/// IMAP IDLE (with automatic polling fallback) even when the window is hidden to tray.
pub fn spawn_mail_monitor(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut workers: HashMap<String, JoinHandle<()>> = HashMap::new();

        loop {
            let accounts = {
                let state = app.state::<AppState>();
                let Ok(store) = state.store.lock() else {
                    tokio::time::sleep(ACCOUNT_SCAN_INTERVAL).await;
                    continue;
                };
                store.list_accounts().unwrap_or_default()
            };

            let active_ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
            workers.retain(|id, handle| {
                let keep = active_ids.contains(id);
                if !keep {
                    handle.abort();
                }
                keep
            });

            for acc in accounts {
                if workers.contains_key(&acc.id) {
                    continue;
                }
                let app_clone = app.clone();
                let account_id = acc.id.clone();
                let handle = tauri::async_runtime::spawn(async move {
                    run_account_watcher(app_clone, account_id).await;
                });
                workers.insert(acc.id, handle);
            }

            tokio::time::sleep(ACCOUNT_SCAN_INTERVAL).await;
        }
    });
}

async fn run_account_watcher(app: AppHandle, account_id: String) {
    // Give the UI a moment to mount before starting background IDLE watchers.
    tokio::time::sleep(Duration::from_secs(2)).await;

    let mut error_streak: u32 = 0;
    let mut backfilled_once = false;

    loop {
        let (account, had_messages_before, multi_account, fallback_secs, window_days, inbox_id, db_path) = {
            let state = app.state::<AppState>();
            let Ok(store) = state.store.lock() else {
                tokio::time::sleep(Duration::from_secs(10)).await;
                continue;
            };
            let all = store.list_accounts().unwrap_or_default();
            let multi = all.len() > 1;
            let Some(account) = all.into_iter().find(|a| a.id == account_id) else {
                return;
            };
            let folders = store.list_folders(&account_id).unwrap_or_default();
            let had = folders.iter().any(|f| f.total_count > 0);
            let inbox_id = folders
                .into_iter()
                .find(|f| f.role == FolderRole::Inbox)
                .map(|f| f.id);
            let interval = store
                .get_setting("sync_interval_secs")
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(60);
            let window = store
                .get_setting("sync_window_days")
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(90);
            (
                account,
                had,
                multi,
                interval,
                window,
                inbox_id,
                state.db_path().to_path_buf(),
            )
        };

        let secret = {
            let state = app.state::<AppState>();
            match state.ensure_fresh_secret(&account).await {
                Ok(s) => s,
                Err(_) => {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                    continue;
                }
            }
        };

        // Sync Inbox on entry / wake-up.
        if let Ok(sync_store) = MailStore::open(&db_path)
            && let Ok(report) =
                sync_account_with_progress(sync_store, &account, &secret, 50, |_| {}).await
        {
            error_streak = 0;
            let _ = app.emit(
                "kbox:account-synced",
                AccountSyncedEvent {
                    account_id: account.id.clone(),
                    messages_added: report.messages_added,
                },
            );
            if had_messages_before && !report.new_notices.is_empty() {
                send_new_mail_notification(
                    &app,
                    &account.email,
                    multi_account,
                    &report.new_notices,
                );
            }
        }

        // Gentle background header backfill for the configured Sync Window.
        if !backfilled_once
            && let Some(ref fid) = inbox_id
        {
            backfilled_once = true;
            for _ in 0..10 {
                let Ok(bf_store) = MailStore::open(&db_path) else {
                    break;
                };
                match backfill_folder_headers_with_progress(
                    bf_store,
                    &account,
                    &secret,
                    fid,
                    window_days,
                    150,
                    |_| {},
                )
                .await
                {
                    Ok((added, has_more)) => {
                        if added > 0 {
                            let _ = app.emit(
                                "kbox:account-synced",
                                AccountSyncedEvent {
                                    account_id: account.id.clone(),
                                    messages_added: added,
                                },
                            );
                        }
                        if !has_more || added == 0 {
                            break;
                        }
                    }
                    Err(_) => break,
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }

        // Wait for real-time push via IMAP IDLE (RFC 2177).
        match wait_for_inbox_activity(&account, &secret, IDLE_RENEW_DURATION).await {
            Ok(_) => {
                error_streak = 0;
            }
            Err(_) => {
                error_streak = error_streak.saturating_add(1);
                let base = if fallback_secs == 0 {
                    60
                } else {
                    fallback_secs.max(30)
                };
                let wait_secs = (base * u64::from(error_streak.min(4))).min(300);
                tokio::time::sleep(Duration::from_secs(wait_secs)).await;
            }
        }
    }
}
