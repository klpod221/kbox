// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use chrono::Utc;
use kbox_core::models::{AccountProvider, OAuthAppMeta, SavedPasswordMeta, VaultStatus};
use kbox_core::oauth::OAuthProvider;
use serde::Deserialize;
use tauri::State;
use uuid::Uuid;

use crate::state::{AppState, oauth_app_secret_key, saved_password_secret_key};

#[derive(Debug, Clone, Deserialize)]
pub struct SaveOAuthAppInput {
    pub id: Option<String>,
    pub name: String,
    pub provider: OAuthProvider,
    pub client_id: String,
    pub client_secret: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SavePasswordInput {
    pub id: Option<String>,
    pub name: String,
    pub username_hint: String,
    pub provider: AccountProvider,
    pub password: Option<String>,
}

#[tauri::command]
pub fn get_vault_status(state: State<'_, AppState>) -> Result<VaultStatus, String> {
    let (oauth_app_count, saved_password_count) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let oa = store.list_oauth_apps().map_err(|e| e.to_string())?.len();
        let pw = store
            .list_saved_passwords()
            .map_err(|e| e.to_string())?
            .len();
        (oa, pw)
    };
    let account_secret_count = state.vault_secret_count()?;
    Ok(VaultStatus {
        backend: state.vault_backend(),
        oauth_app_count,
        saved_password_count,
        account_secret_count,
    })
}

#[tauri::command]
pub fn list_oauth_apps(state: State<'_, AppState>) -> Result<Vec<OAuthAppMeta>, String> {
    let mut apps = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.list_oauth_apps().map_err(|e| e.to_string())?
    };
    for app in &mut apps {
        app.has_secret = state
            .load_raw_secret(&oauth_app_secret_key(&app.id))?
            .is_some_and(|s| !s.trim().is_empty());
    }
    Ok(apps)
}

#[tauri::command]
pub fn save_oauth_app(
    state: State<'_, AppState>,
    input: SaveOAuthAppInput,
) -> Result<OAuthAppMeta, String> {
    let name = input.name.trim();
    let client_id = input.client_id.trim();
    if name.is_empty() || client_id.is_empty() {
        return Err("Name and Client ID are required.".to_string());
    }
    let id = input
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let now = Utc::now().timestamp();

    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .upsert_oauth_app(&id, name, input.provider, client_id, now)
            .map_err(|e| e.to_string())?;
    }

    if let Some(secret) = input.client_secret.as_deref()
        && !secret.trim().is_empty()
    {
        state.save_raw_secret(&oauth_app_secret_key(&id), secret)?;
    }

    let mut meta = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .get_oauth_app(&id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "OAuth app not found after save".to_string())?
    };
    meta.has_secret = state
        .load_raw_secret(&oauth_app_secret_key(&id))?
        .is_some_and(|s| !s.trim().is_empty());
    Ok(meta)
}

#[tauri::command]
pub fn delete_oauth_app(state: State<'_, AppState>, id: String) -> Result<(), String> {
    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.delete_oauth_app(&id).map_err(|e| e.to_string())?;
    }
    state.delete_raw_secret(&oauth_app_secret_key(&id))?;
    Ok(())
}

#[tauri::command]
pub fn list_saved_passwords(state: State<'_, AppState>) -> Result<Vec<SavedPasswordMeta>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_saved_passwords().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_password_entry(
    state: State<'_, AppState>,
    input: SavePasswordInput,
) -> Result<SavedPasswordMeta, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Name is required.".to_string());
    }
    let is_new = input.id.as_deref().is_none_or(|s| s.trim().is_empty());
    let id = input
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    if is_new && input.password.as_deref().is_none_or(str::is_empty) {
        return Err("Password is required.".to_string());
    }

    let now = Utc::now().timestamp();
    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .upsert_saved_password(&id, name, input.username_hint.trim(), input.provider, now)
            .map_err(|e| e.to_string())?;
    }

    if let Some(pw) = input.password.as_deref()
        && !pw.is_empty()
    {
        state.save_raw_secret(&saved_password_secret_key(&id), pw)?;
    }

    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .get_saved_password(&id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Saved password not found after save".to_string())
}

#[tauri::command]
pub fn delete_saved_password(state: State<'_, AppState>, id: String) -> Result<(), String> {
    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.delete_saved_password(&id).map_err(|e| e.to_string())?;
    }
    state.delete_raw_secret(&saved_password_secret_key(&id))?;
    Ok(())
}
