// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use kbox_core::models::{MessageDetail, MessageSummary, SearchQuery};
use kbox_core::sanitize::{SanitizedHtml, sanitize_email_html};
use tauri::State;

use crate::state::AppState;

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
pub fn search_messages(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> Result<Vec<MessageSummary>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.search_messages(&query).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_message_flags(
    state: State<'_, AppState>,
    message_ids: Vec<String>,
    is_read: Option<bool>,
    is_starred: Option<bool>,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .set_message_flags(&message_ids, is_read, is_starred)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn sanitize_html(raw_html: String, allow_remote_images: bool) -> SanitizedHtml {
    sanitize_email_html(&raw_html, allow_remote_images)
}

#[tauri::command]
pub fn delete_messages(
    state: State<'_, AppState>,
    message_ids: Vec<String>,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_messages(&message_ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_messages(
    state: State<'_, AppState>,
    message_ids: Vec<String>,
    target_folder_id: String,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .move_messages(&message_ids, &target_folder_id)
        .map_err(|e| e.to_string())
}
