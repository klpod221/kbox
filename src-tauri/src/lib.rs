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
            app.manage(AppState::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::accounts::list_accounts,
            commands::accounts::list_folders,
            commands::mail::list_messages,
            commands::mail::get_message,
            commands::mail::search_messages,
            commands::mail::set_message_flags,
            commands::settings::get_app_settings,
            commands::settings::save_app_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KBox");
}
