// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use klpod221_core::{UpdateInfo, check_github_latest};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

const KEY_THEME: &str = "theme";
const KEY_SYNC_INTERVAL_SECS: &str = "sync_interval_secs";
const KEY_REMOTE_IMAGES_POLICY: &str = "remote_images_policy";
const KEY_GMAIL_CLIENT_ID: &str = "gmail_client_id";
const KEY_OUTLOOK_CLIENT_ID: &str = "outlook_client_id";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub sync_interval_secs: u32,
    pub remote_images_policy: String,
    pub gmail_client_id: String,
    pub outlook_client_id: String,
}

#[tauri::command]
pub fn get_app_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let theme = store
        .get_setting(KEY_THEME)
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "dark".to_string());
    let sync_interval_secs = store
        .get_setting(KEY_SYNC_INTERVAL_SECS)
        .map_err(|e| e.to_string())?
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(180);
    let remote_images_policy = store
        .get_setting(KEY_REMOTE_IMAGES_POLICY)
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "block".to_string());
    let gmail_client_id = store
        .get_setting(KEY_GMAIL_CLIENT_ID)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();
    let outlook_client_id = store
        .get_setting(KEY_OUTLOOK_CLIENT_ID)
        .map_err(|e| e.to_string())?
        .unwrap_or_default();

    Ok(AppSettings {
        theme,
        sync_interval_secs,
        remote_images_policy,
        gmail_client_id,
        outlook_client_id,
    })
}

#[tauri::command]
pub fn save_app_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .set_setting(KEY_THEME, &settings.theme)
        .map_err(|e| e.to_string())?;
    store
        .set_setting(KEY_SYNC_INTERVAL_SECS, &settings.sync_interval_secs.to_string())
        .map_err(|e| e.to_string())?;
    let policy = if settings.remote_images_policy == "allow" {
        "allow"
    } else {
        "block"
    };
    store
        .set_setting(KEY_REMOTE_IMAGES_POLICY, policy)
        .map_err(|e| e.to_string())?;
    store
        .set_setting(KEY_GMAIL_CLIENT_ID, settings.gmail_client_id.trim())
        .map_err(|e| e.to_string())?;
    store
        .set_setting(KEY_OUTLOOK_CLIENT_ID, settings.outlook_client_id.trim())
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    check_github_latest("klpod221/kbox", env!("CARGO_PKG_VERSION")).await
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("Only http:// and https:// URLs are allowed.".to_string());
    }
    open::that(trimmed).map_err(|e| format!("failed to open URL: {e}"))
}
