// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod autostart;
pub mod commands;
pub mod monitor;
pub mod state;

use kbox_core::storage::MailStore;
use state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};

pub(crate) fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let db_path = data_dir.join("kbox.db");
            let store = MailStore::open(&db_path)
                .map_err(|e| std::io::Error::other(format!("failed to open mail store: {e}")))?;
            let state = AppState::new(store, &data_dir).map_err(std::io::Error::other)?;
            state.migrate_legacy_oauth_settings();
            app.manage(state);

            let show_item = MenuItem::with_id(app, "show", "Open KBox", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("KBox")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder.build(app)?;

            monitor::spawn_mail_monitor(app.handle().clone());
            monitor::spawn_scheduler(app.handle().clone());

            let arg_minimized = std::env::args().any(|a| a == "--minimized");
            let setting_minimized = app
                .state::<AppState>()
                .store
                .lock()
                .ok()
                .and_then(|s| s.get_setting("start_minimized").ok().flatten())
                .map(|v| v == "true")
                .unwrap_or(false);
            if !arg_minimized && !setting_minimized {
                show_main_window(app.handle());
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let close_to_tray = window
                    .try_state::<AppState>()
                    .and_then(|state| {
                        let store = state.store.lock().ok()?;
                        store.get_setting("close_to_tray").ok().flatten()
                    })
                    .map(|v| v != "false")
                    .unwrap_or(true);
                if close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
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
            commands::accounts::update_account_display_name,
            commands::accounts::update_account_password,
            commands::accounts::sync_account,
            commands::accounts::sync_folder,
            commands::accounts::sync_older_messages,
            commands::accounts::search_contacts,
            commands::mail::list_messages,
            commands::mail::get_message,
            commands::mail::fetch_message_body,
            commands::mail::search_messages,
            commands::mail::set_message_flags,
            commands::mail::sanitize_html,
            commands::mail::delete_messages,
            commands::mail::move_messages,
            commands::mail::download_attachment,
            commands::mail::mark_folder_all_read,
            commands::mail::empty_folder,
            commands::compose::send_email,
            commands::compose::save_draft,
            commands::compose::list_drafts,
            commands::compose::delete_draft,
            commands::settings::get_app_settings,
            commands::settings::save_app_settings,
            commands::settings::check_for_updates,
            commands::settings::open_external_url,
            commands::settings::send_test_notification,
            commands::credentials::get_vault_status,
            commands::credentials::list_oauth_apps,
            commands::credentials::save_oauth_app,
            commands::credentials::delete_oauth_app,
            commands::credentials::list_saved_passwords,
            commands::credentials::save_password_entry,
            commands::credentials::delete_saved_password,
            commands::automation::list_templates,
            commands::automation::save_template,
            commands::automation::delete_template,
            commands::automation::list_rules,
            commands::automation::save_rule,
            commands::automation::delete_rule,
            commands::automation::schedule_email,
            commands::automation::list_scheduled_emails,
            commands::automation::cancel_scheduled_email,
            commands::automation::snooze_message,
            commands::automation::list_thread_messages,
        ])
        .run(tauri::generate_context!())
        .expect("error while running KBox");
}
