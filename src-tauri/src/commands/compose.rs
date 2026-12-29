// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::Utc;
use kbox_core::imap::append_to_sent;
use kbox_core::models::{AccountProvider, Draft, FolderRole};
use kbox_core::smtp::{OutgoingEmail, send_email as core_send_email};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub async fn send_email(
    state: State<'_, AppState>,
    account_id: String,
    email: OutgoingEmail,
) -> Result<(), String> {
    let (account, sent_folder) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let account = store
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?;
        let sent = store
            .list_folders(&account_id)
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|f| f.role == FolderRole::Sent)
            .map(|f| f.remote_name);
        (account, sent)
    };

    let secret = state.ensure_fresh_secret(&account).await?;
    let raw = core_send_email(&account, &secret, &email)
        .await
        .map_err(|e| e.to_string())?;

    // Save recipients to contacts with a higher boost so frequent recipients rank first.
    if let Ok(store) = state.store.lock() {
        let now = Utc::now().timestamp();
        for addr in email.to.iter().chain(&email.cc).chain(&email.bcc) {
            let _ = store.upsert_contact(addr, "", 2, now);
        }
    }

    // Gmail SMTP automatically copies sent mail to [Gmail]/Sent Mail.
    if account.provider != AccountProvider::Gmail
        && let Some(remote_name) = sent_folder
    {
        let _ = append_to_sent(&account, &secret, &remote_name, &raw).await;
    }

    Ok(())
}

#[tauri::command]
pub fn save_draft(state: State<'_, AppState>, draft: Draft) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_draft(&draft).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_drafts(state: State<'_, AppState>, account_id: String) -> Result<Vec<Draft>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_drafts(&account_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_draft(state: State<'_, AppState>, draft_id: String) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_draft(&draft_id).map_err(|e| e.to_string())
}
