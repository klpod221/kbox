// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::Utc;
use kbox_core::models::{EmailTemplate, MailRule, MessageDetail, ScheduledEmail, SnoozedMessage};
use kbox_core::smtp::OutgoingEmail;
use tauri::State;
use uuid::Uuid;

use crate::state::AppState;

#[tauri::command]
pub fn list_templates(state: State<'_, AppState>) -> Result<Vec<EmailTemplate>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_templates().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_template(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    subject: String,
    body_html: String,
    body_text: String,
) -> Result<EmailTemplate, String> {
    let tpl = EmailTemplate {
        id: id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| Uuid::new_v4().to_string()),
        name: name.trim().to_string(),
        subject,
        body_html,
        body_text,
        updated_at_unix: Utc::now().timestamp(),
    };
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_template(&tpl).map_err(|e| e.to_string())?;
    Ok(tpl)
}

#[tauri::command]
pub fn delete_template(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_template(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_rules(state: State<'_, AppState>) -> Result<Vec<MailRule>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_rules().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_rule(
    state: State<'_, AppState>,
    id: Option<String>,
    name: String,
    enabled: bool,
    match_field: String,
    match_value: String,
    action_kind: String,
) -> Result<MailRule, String> {
    let rule = MailRule {
        id: id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| Uuid::new_v4().to_string()),
        name: name.trim().to_string(),
        enabled,
        match_field,
        match_value: match_value.trim().to_string(),
        action_kind,
        created_at_unix: Utc::now().timestamp(),
    };
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.upsert_rule(&rule).map_err(|e| e.to_string())?;
    Ok(rule)
}

#[tauri::command]
pub fn delete_rule(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_rule(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn schedule_email(
    state: State<'_, AppState>,
    account_id: String,
    email: OutgoingEmail,
    send_at_unix: i64,
) -> Result<ScheduledEmail, String> {
    let email_json = serde_json::to_string(&email).map_err(|e| e.to_string())?;
    let item = ScheduledEmail {
        id: Uuid::new_v4().to_string(),
        account_id,
        email_json,
        send_at_unix,
        created_at_unix: Utc::now().timestamp(),
    };
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.schedule_email(&item).map_err(|e| e.to_string())?;
    Ok(item)
}

#[tauri::command]
pub fn list_scheduled_emails(state: State<'_, AppState>) -> Result<Vec<ScheduledEmail>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_scheduled_emails().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn cancel_scheduled_email(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_scheduled_email(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn snooze_message(
    state: State<'_, AppState>,
    message_id: String,
    wake_at_unix: i64,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let Some((account_id, _, _, _)) = store
        .get_message_imap_location(&message_id)
        .map_err(|e| e.to_string())?
    else {
        return Err("Message not found.".to_string());
    };
    store
        .snooze_message(&SnoozedMessage {
            message_id,
            account_id,
            wake_at_unix,
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_thread_messages(
    state: State<'_, AppState>,
    account_id: String,
    thread_id: String,
) -> Result<Vec<MessageDetail>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .list_thread_messages(&account_id, &thread_id)
        .map_err(|e| e.to_string())
}
