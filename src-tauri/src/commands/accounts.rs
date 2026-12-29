// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use kbox_core::models::{Account, Folder};
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn list_accounts(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_accounts().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_folders(
    state: State<'_, AppState>,
    account_id: String,
) -> Result<Vec<Folder>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_folders(&account_id).map_err(|e| e.to_string())
}
