// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use klpod221_core::{UpdateInfo, check_github_latest};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::state::{AppState, VAULT_KEY_GMAIL_SECRET, VAULT_KEY_OUTLOOK_SECRET};

const KEY_THEME: &str = "theme";
const KEY_ACCENT_HEX: &str = "accent_hex";
const KEY_SYNC_INTERVAL_SECS: &str = "sync_interval_secs";
const KEY_SYNC_WINDOW_DAYS: &str = "sync_window_days";
const KEY_REMOTE_IMAGES_POLICY: &str = "remote_images_policy";
const KEY_CLOSE_TO_TRAY: &str = "close_to_tray";
const KEY_NOTIFICATIONS_ENABLED: &str = "notifications_enabled";
const KEY_CONVERSATION_VIEW: &str = "conversation_view";
const KEY_LAUNCH_AT_STARTUP: &str = "launch_at_startup";
const KEY_START_MINIMIZED: &str = "start_minimized";
const KEY_GMAIL_CLIENT_ID: &str = "gmail_client_id";
const KEY_OUTLOOK_CLIENT_ID: &str = "outlook_client_id";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub accent_hex: String,
    pub sync_interval_secs: u32,
    pub sync_window_days: u32,
    pub remote_images_policy: String,
    pub close_to_tray: bool,
    pub notifications_enabled: bool,
    pub conversation_view: bool,
    pub launch_at_startup: bool,
    pub start_minimized: bool,
    pub gmail_client_id: String,
    pub gmail_client_secret: String,
    pub outlook_client_id: String,
    pub outlook_client_secret: String,
}

#[tauri::command]
pub fn get_app_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let (
        theme,
        accent_hex,
        sync_interval_secs,
        sync_window_days,
        remote_images_policy,
        close_to_tray,
        notifications_enabled,
        conversation_view,
        launch_at_startup,
        start_minimized,
        gmail_client_id,
        outlook_client_id,
    ) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let theme = store
            .get_setting(KEY_THEME)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| "dark".to_string());
        let accent_hex = store
            .get_setting(KEY_ACCENT_HEX)
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let sync_interval_secs = store
            .get_setting(KEY_SYNC_INTERVAL_SECS)
            .map_err(|e| e.to_string())?
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(60);
        let sync_window_days = store
            .get_setting(KEY_SYNC_WINDOW_DAYS)
            .map_err(|e| e.to_string())?
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(90);
        let remote_images_policy = store
            .get_setting(KEY_REMOTE_IMAGES_POLICY)
            .map_err(|e| e.to_string())?
            .unwrap_or_else(|| "block".to_string());
        let close_to_tray = store
            .get_setting(KEY_CLOSE_TO_TRAY)
            .map_err(|e| e.to_string())?
            .map(|v| v != "false")
            .unwrap_or(true);
        let notifications_enabled = store
            .get_setting(KEY_NOTIFICATIONS_ENABLED)
            .map_err(|e| e.to_string())?
            .map(|v| v != "false")
            .unwrap_or(true);
        let conversation_view = store
            .get_setting(KEY_CONVERSATION_VIEW)
            .map_err(|e| e.to_string())?
            .map(|v| v != "false")
            .unwrap_or(true);
        let launch_at_startup = store
            .get_setting(KEY_LAUNCH_AT_STARTUP)
            .map_err(|e| e.to_string())?
            .map(|v| v == "true")
            .unwrap_or(false);
        let start_minimized = store
            .get_setting(KEY_START_MINIMIZED)
            .map_err(|e| e.to_string())?
            .map(|v| v == "true")
            .unwrap_or(false);
        let gmail_client_id = store
            .get_setting(KEY_GMAIL_CLIENT_ID)
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        let outlook_client_id = store
            .get_setting(KEY_OUTLOOK_CLIENT_ID)
            .map_err(|e| e.to_string())?
            .unwrap_or_default();
        (
            theme,
            accent_hex,
            sync_interval_secs,
            sync_window_days,
            remote_images_policy,
            close_to_tray,
            notifications_enabled,
            conversation_view,
            launch_at_startup,
            start_minimized,
            gmail_client_id,
            outlook_client_id,
        )
    };

    let gmail_client_secret = state.load_oauth_client_secret(VAULT_KEY_GMAIL_SECRET)?;
    let outlook_client_secret = state.load_oauth_client_secret(VAULT_KEY_OUTLOOK_SECRET)?;

    Ok(AppSettings {
        theme,
        accent_hex,
        sync_interval_secs,
        sync_window_days,
        remote_images_policy,
        close_to_tray,
        notifications_enabled,
        conversation_view,
        launch_at_startup,
        start_minimized,
        gmail_client_id,
        gmail_client_secret,
        outlook_client_id,
        outlook_client_secret,
    })
}

#[tauri::command]
pub fn save_app_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<(), String> {
    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_THEME, &settings.theme)
            .map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_ACCENT_HEX, settings.accent_hex.trim())
            .map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_SYNC_INTERVAL_SECS, &settings.sync_interval_secs.to_string())
            .map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_SYNC_WINDOW_DAYS, &settings.sync_window_days.to_string())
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
            .set_setting(
                KEY_CLOSE_TO_TRAY,
                if settings.close_to_tray { "true" } else { "false" },
            )
            .map_err(|e| e.to_string())?;
        store
            .set_setting(
                KEY_NOTIFICATIONS_ENABLED,
                if settings.notifications_enabled {
                    "true"
                } else {
                    "false"
                },
            )
            .map_err(|e| e.to_string())?;
        store
            .set_setting(
                KEY_CONVERSATION_VIEW,
                if settings.conversation_view {
                    "true"
                } else {
                    "false"
                },
            )
            .map_err(|e| e.to_string())?;
        store
            .set_setting(
                KEY_LAUNCH_AT_STARTUP,
                if settings.launch_at_startup {
                    "true"
                } else {
                    "false"
                },
            )
            .map_err(|e| e.to_string())?;
        store
            .set_setting(
                KEY_START_MINIMIZED,
                if settings.start_minimized {
                    "true"
                } else {
                    "false"
                },
            )
            .map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_GMAIL_CLIENT_ID, settings.gmail_client_id.trim())
            .map_err(|e| e.to_string())?;
        store
            .set_setting(KEY_OUTLOOK_CLIENT_ID, settings.outlook_client_id.trim())
            .map_err(|e| e.to_string())?;
    }
    state.save_oauth_client_secret(VAULT_KEY_GMAIL_SECRET, &settings.gmail_client_secret)?;
    state.save_oauth_client_secret(VAULT_KEY_OUTLOOK_SECRET, &settings.outlook_client_secret)?;
    let _ = crate::autostart::set_autostart(settings.launch_at_startup, settings.start_minimized);
    Ok(())
}

#[tauri::command]
pub async fn check_for_updates() -> Result<UpdateInfo, String> {
    check_github_latest("klpod221/kbox", env!("CARGO_PKG_VERSION")).await
}

#[tauri::command]
pub fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("https://")
        && !lower.starts_with("http://")
        && !lower.starts_with("mailto:")
    {
        return Err("Only http://, https://, and mailto: URLs are allowed.".to_string());
    }
    open::that(trimmed).map_err(|e| format!("failed to open URL: {e}"))
}

#[tauri::command]
pub fn send_test_notification(app: AppHandle) -> Result<(), String> {
    crate::monitor::show_clickable_notification(
        &app,
        "KBox".to_string(),
        "Desktop notifications are working.".to_string(),
        crate::monitor::OpenMessageEvent::default(),
    );
    Ok(())
}
