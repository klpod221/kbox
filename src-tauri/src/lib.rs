// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod commands;
pub mod state;

use kbox_core::storage::MailStore;
use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("kbox.db");
            let store = MailStore::open(&db_path)
                .map_err(|e| std::io::Error::other(format!("failed to open mail store: {e}")))?;
            let state = AppState::new(store, &data_dir).map_err(std::io::Error::other)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::accounts::list_provider_presets,
            commands::accounts::list_accounts,
            commands::accounts::list_folders,
            commands::accounts::test_account_connection,
            commands::accounts::add_imap_account,
            commands::accounts::start_oauth_account,
            commands::accounts::delete_account,
            commands::accounts::update_account_signature,
            commands::accounts::sync_account,
            commands::mail::list_messages,
            commands::mail::get_message,
            commands::mail::search_messages,
            commands::mail::set_message_flags,
            commands::mail::sanitize_html,
            commands::mail::delete_messages,
            commands::mail::move_messages,
            commands::compose::send_email,
            commands::compose::save_draft,
            commands::compose::list_drafts,
            commands::compose::delete_draft,
            commands::settings::get_app_settings,
            commands::settings::save_app_settings,
            commands::settings::check_for_updates,
            commands::settings::open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KBox");
}
