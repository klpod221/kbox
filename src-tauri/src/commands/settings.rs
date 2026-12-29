// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

const KEY_THEME: &str = "theme";
const KEY_SYNC_INTERVAL_SECS: &str = "sync_interval_secs";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub sync_interval_secs: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            sync_interval_secs: 180,
        }
    }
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

    Ok(AppSettings {
        theme,
        sync_interval_secs,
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
    Ok(())
}
