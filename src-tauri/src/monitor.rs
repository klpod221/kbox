// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::time::Duration;

use kbox_core::imap::{
    NewMessageNotice, backfill_folder_headers_with_progress, sync_account_with_progress,
    sync_inbox_new_messages, wait_for_inbox_activity,
};
use kbox_core::models::{Account, AccountSecret, FolderRole};
use kbox_core::storage::MailStore;
use serde::Serialize;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Emitter, Manager};
#[cfg(not(target_os = "linux"))]
use tauri_plugin_notification::NotificationExt;

use crate::state::AppState;

const IDLE_RENEW_DURATION: Duration = Duration::from_secs(14 * 60);
const ACCOUNT_SCAN_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize)]
pub struct AccountSyncedEvent {
    pub account_id: String,
    pub messages_added: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct OpenMessageEvent {
    pub account_id: Option<String>,
    pub folder_id: Option<String>,
    pub message_id: Option<String>,
}

/// Shows a native OS notification that opens/focuses KBox (and optionally navigates
/// to a specific email) when clicked.
pub fn show_clickable_notification(
    app: &AppHandle,
    title: String,
    body: String,
    open_event: OpenMessageEvent,
) {
    #[cfg(target_os = "linux")]
    {
        let app_clone = app.clone();
        std::thread::spawn(move || {
            let show_res = notify_rust::Notification::new()
                .summary(&title)
                .body(&body)
                .appname("KBox")
                .icon("com.klpod221.KBox")
                .action("default", "Open Mail")
                .show();
            match show_res {
                Ok(handle) => {
                    handle.wait_for_action(|action| {
                        if action == "default" {
                            crate::show_main_window(&app_clone);
                            let _ = app_clone.emit("kbox:open-message", open_event.clone());
                        }
                    });
                }
                Err(err) => {
                    eprintln!("[kbox] failed to show OS notification: {err}");
                }
            }
        });
    }

    #[cfg(not(target_os = "linux"))]
    {
        let _ = open_event;
        if let Err(err) = app.notification().builder().title(title).body(body).show() {
            eprintln!("[kbox] failed to show OS notification: {err}");
        }
    }
}

/// Sends a native OS notification summarizing newly arrived unread messages.
pub fn send_new_mail_notification(
    app: &AppHandle,
    account_id: &str,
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

    let newest = notices.last();
    show_clickable_notification(
        app,
        title,
        body,
        OpenMessageEvent {
            account_id: Some(account_id.to_string()),
            folder_id: newest.map(|n| n.folder_id.clone()),
            message_id: newest.map(|n| n.message_id.clone()),
        },
    );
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

fn spawn_header_backfill(
    app: AppHandle,
    db_path: std::path::PathBuf,
    account: Account,
    secret: AccountSecret,
    inbox_id: String,
    window_days: u32,
) {
    tauri::async_runtime::spawn(async move {
        // Delay slightly so startup sync & real-time IDLE connect first.
        tokio::time::sleep(Duration::from_secs(5)).await;
        for _ in 0..10 {
            let Ok(bf_store) = MailStore::open(&db_path) else {
                break;
            };
            match backfill_folder_headers_with_progress(
                bf_store,
                &account,
                &secret,
                &inbox_id,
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
                Err(err) => {
                    eprintln!("[kbox-backfill] {}: {err}", account.email);
                    break;
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

async fn run_account_watcher(app: AppHandle, account_id: String) {
    // Give the UI a moment to mount before starting background IDLE watchers.
    tokio::time::sleep(Duration::from_secs(2)).await;

    let mut error_streak: u32 = 0;
    let mut initial_sync_done = false;
    let mut backfill_spawned = false;

    loop {
        let (
            account,
            had_messages_before,
            multi_account,
            fallback_secs,
            window_days,
            inbox_id,
            known_max_uid,
            db_path,
        ) = {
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
            let known_max_uid = inbox_id
                .as_deref()
                .and_then(|fid| store.max_uid_in_folder(fid).ok())
                .unwrap_or(0);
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
                known_max_uid,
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

        // Use fast Inbox-only sync on IDLE wake-ups; full folder discovery only once on startup.
        let mut latest_max_uid = known_max_uid;
        if let Ok(sync_store) = MailStore::open(&db_path) {
            let sync_outcome = if initial_sync_done
                && let Some(ref fid) = inbox_id
            {
                sync_inbox_new_messages(sync_store, &account, &secret, fid, 50).await
            } else {
                sync_account_with_progress(sync_store, &account, &secret, 50, |_| {})
                    .await
                    .map(|report| (report.messages_added, report.new_notices))
            };

            match sync_outcome {
                Ok((added, notices)) => {
                    initial_sync_done = true;
                    error_streak = 0;
                    if let Some(ref fid) = inbox_id
                        && let Ok(store) = app.state::<AppState>().store.lock()
                    {
                        latest_max_uid = store.max_uid_in_folder(fid).unwrap_or(known_max_uid);
                    }
                    let _ = app.emit(
                        "kbox:account-synced",
                        AccountSyncedEvent {
                            account_id: account.id.clone(),
                            messages_added: added,
                        },
                    );
                    if had_messages_before && !notices.is_empty() {
                        send_new_mail_notification(
                            &app,
                            &account.id,
                            &account.email,
                            multi_account,
                            &notices,
                        );
                    }
                }
                Err(err) => {
                    eprintln!("[kbox-sync] {}: {err}", account.email);
                }
            }
        }

        // Run header backfill in its own detached task so it NEVER blocks real-time IDLE.
        if !backfill_spawned
            && let Some(ref fid) = inbox_id
        {
            backfill_spawned = true;
            spawn_header_backfill(
                app.clone(),
                db_path.clone(),
                account.clone(),
                secret.clone(),
                fid.clone(),
                window_days,
            );
        }

        // Wait for real-time push via IMAP IDLE (RFC 2177).
        match wait_for_inbox_activity(&account, &secret, latest_max_uid, IDLE_RENEW_DURATION).await
        {
            Ok(_) => {
                error_streak = 0;
            }
            Err(err) => {
                eprintln!("[kbox-idle] {}: {err}", account.email);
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

/// Periodically dispatches due scheduled emails and wakes snoozed reminders.
pub fn spawn_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(20)).await;
            let now = chrono::Utc::now().timestamp();

            let (due_scheduled, due_snoozed) = {
                let state = app.state::<AppState>();
                let Ok(store) = state.store.lock() else {
                    continue;
                };
                let sched = store.take_due_scheduled_emails(now).unwrap_or_default();
                let snoozed = store.take_due_snoozed_messages(now).unwrap_or_default();
                (sched, snoozed)
            };

            for item in due_scheduled {
                let Ok(email) =
                    serde_json::from_str::<kbox_core::smtp::OutgoingEmail>(&item.email_json)
                else {
                    continue;
                };
                let (account, sent_folder) = {
                    let state = app.state::<AppState>();
                    let Ok(store) = state.store.lock() else {
                        continue;
                    };
                    let acc = store
                        .list_accounts()
                        .ok()
                        .and_then(|list| list.into_iter().find(|a| a.id == item.account_id));
                    let sent = store.list_folders(&item.account_id).ok().and_then(|fs| {
                        fs.into_iter()
                            .find(|f| f.role == FolderRole::Sent)
                            .map(|f| f.remote_name)
                    });
                    (acc, sent)
                };
                let Some(account) = account else {
                    continue;
                };
                let secret = {
                    let state = app.state::<AppState>();
                    state.ensure_fresh_secret(&account).await.ok()
                };
                let Some(secret) = secret else {
                    continue;
                };
                if let Ok(raw) = kbox_core::smtp::send_email(&account, &secret, &email).await {
                    if let Ok(store) = app.state::<AppState>().store.lock() {
                        for addr in email.to.iter().chain(&email.cc).chain(&email.bcc) {
                            let _ = store.upsert_contact(addr, "", 2, now);
                        }
                    }
                    if account.provider != kbox_core::models::AccountProvider::Gmail
                        && let Some(remote_name) = sent_folder
                    {
                        let _ =
                            kbox_core::imap::append_to_sent(&account, &secret, &remote_name, &raw)
                                .await;
                    }
                    show_clickable_notification(
                        &app,
                        "Scheduled email sent".to_string(),
                        email.subject.clone(),
                        OpenMessageEvent {
                            account_id: Some(account.id.clone()),
                            folder_id: None,
                            message_id: None,
                        },
                    );
                    let _ = app.emit(
                        "kbox:account-synced",
                        AccountSyncedEvent {
                            account_id: account.id,
                            messages_added: 0,
                        },
                    );
                }
            }

            for item in due_snoozed {
                let subj = {
                    let state = app.state::<AppState>();
                    let Ok(store) = state.store.lock() else {
                        continue;
                    };
                    let _ = store.set_message_flags(
                        std::slice::from_ref(&item.message_id),
                        Some(false),
                        None,
                    );
                    store
                        .get_message(&item.message_id)
                        .ok()
                        .flatten()
                        .map(|m| m.subject)
                        .unwrap_or_else(|| "(No subject)".to_string())
                };
                show_clickable_notification(
                    &app,
                    "Snoozed email reminder".to_string(),
                    subj,
                    OpenMessageEvent {
                        account_id: Some(item.account_id.clone()),
                        folder_id: None,
                        message_id: Some(item.message_id.clone()),
                    },
                );
                let _ = app.emit(
                    "kbox:account-synced",
                    AccountSyncedEvent {
                        account_id: item.account_id,
                        messages_added: 1,
                    },
                );
            }
        }
    });
}
