// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use chrono::Utc;
use kbox_core::imap::{
    SyncReport, sync_account as core_sync_account, sync_folder as core_sync_folder,
    test_imap_connection,
};
use kbox_core::models::{Account, AccountProvider, AccountSecret, AuthKind, Folder};
use kbox_core::oauth::{
    LoopbackServer, OAuthProvider, build_authorize_url, exchange_code, generate_pkce_pair,
};
use kbox_core::presets::{ProviderPreset, all_provider_presets};
use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_notification::NotificationExt;
use uuid::Uuid;

use crate::state::{AppState, VAULT_KEY_GMAIL_SECRET, VAULT_KEY_OUTLOOK_SECRET};

#[derive(Debug, Clone, Deserialize)]
pub struct AddImapAccountInput {
    pub email: String,
    pub display_name: String,
    pub provider: AccountProvider,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_tls: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls: bool,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartOAuthAccountInput {
    pub email: String,
    pub display_name: String,
    pub provider: OAuthProvider,
    pub client_id: String,
    pub client_secret: Option<String>,
}

fn build_imap_account(id: String, input: &AddImapAccountInput) -> Account {
    let display_name = if input.display_name.trim().is_empty() {
        input.email.trim().to_string()
    } else {
        input.display_name.trim().to_string()
    };
    Account {
        id,
        email: input.email.trim().to_string(),
        display_name,
        provider: input.provider,
        auth_kind: AuthKind::ImapPassword,
        imap_host: input.imap_host.trim().to_string(),
        imap_port: input.imap_port,
        imap_tls: input.imap_tls,
        smtp_host: input.smtp_host.trim().to_string(),
        smtp_port: input.smtp_port,
        smtp_tls: input.smtp_tls,
        signature: String::new(),
        created_at_unix: Utc::now().timestamp(),
    }
}

#[tauri::command]
pub fn list_provider_presets() -> Vec<ProviderPreset> {
    all_provider_presets()
}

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

#[tauri::command]
pub async fn test_account_connection(input: AddImapAccountInput) -> Result<usize, String> {
    let account = build_imap_account("test".to_string(), &input);
    let secret = AccountSecret::Password {
        imap_password: input.password.clone(),
        smtp_password: input.password,
    };
    test_imap_connection(&account, &secret)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_imap_account(
    state: State<'_, AppState>,
    input: AddImapAccountInput,
) -> Result<Account, String> {
    let account = build_imap_account(Uuid::new_v4().to_string(), &input);
    let secret = AccountSecret::Password {
        imap_password: input.password.clone(),
        smtp_password: input.password,
    };

    test_imap_connection(&account, &secret)
        .await
        .map_err(|e| e.to_string())?;

    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.upsert_account(&account).map_err(|e| e.to_string())?;
    }
    state.save_secret(&account.id, &secret)?;

    Ok(account)
}

#[tauri::command]
pub async fn start_oauth_account(
    state: State<'_, AppState>,
    input: StartOAuthAccountInput,
) -> Result<Account, String> {
    let client_id = input.client_id.trim().to_string();
    if client_id.is_empty() {
        return Err("OAuth Client ID is required".to_string());
    }

    let server = LoopbackServer::bind().await.map_err(|e| e.to_string())?;
    let redirect_uri = server.redirect_uri();
    let pkce = generate_pkce_pair();
    let auth_url = build_authorize_url(
        input.provider,
        &client_id,
        &redirect_uri,
        &pkce,
        Some(&input.email),
    )
    .map_err(|e| e.to_string())?;

    open::that(&auth_url).map_err(|e| format!("failed to open browser: {e}"))?;

    let code = server
        .wait_for_code(&pkce.state, Duration::from_secs(180))
        .await
        .map_err(|e| e.to_string())?;

    let token = exchange_code(
        input.provider,
        &client_id,
        input.client_secret.as_deref(),
        &code,
        &redirect_uri,
        &pkce.verifier,
    )
    .await
    .map_err(|e| e.to_string())?;

    let (
        provider,
        auth_kind,
        imap_host,
        imap_port,
        smtp_host,
        smtp_port,
        smtp_tls,
        setting_key,
        secret_key,
    ) = match input.provider {
        OAuthProvider::Gmail => (
            AccountProvider::Gmail,
            AuthKind::OAuth2Gmail,
            "imap.gmail.com",
            993,
            "smtp.gmail.com",
            465,
            true,
            "gmail_client_id",
            VAULT_KEY_GMAIL_SECRET,
        ),
        OAuthProvider::Outlook => (
            AccountProvider::Outlook,
            AuthKind::OAuth2Outlook,
            "outlook.office365.com",
            993,
            "smtp.office365.com",
            587,
            false,
            "outlook_client_id",
            VAULT_KEY_OUTLOOK_SECRET,
        ),
    };

    let display_name = if input.display_name.trim().is_empty() {
        input.email.trim().to_string()
    } else {
        input.display_name.trim().to_string()
    };

    let account = Account {
        id: Uuid::new_v4().to_string(),
        email: input.email.trim().to_string(),
        display_name,
        provider,
        auth_kind,
        imap_host: imap_host.to_string(),
        imap_port,
        imap_tls: true,
        smtp_host: smtp_host.to_string(),
        smtp_port,
        smtp_tls,
        signature: String::new(),
        created_at_unix: Utc::now().timestamp(),
    };

    let secret = AccountSecret::OAuth2 {
        access_token: token.access_token,
        refresh_token: token.refresh_token.unwrap_or_default(),
        expires_at_unix: Utc::now().timestamp() + token.expires_in,
    };

    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.upsert_account(&account).map_err(|e| e.to_string())?;
        let _ = store.set_setting(setting_key, &client_id);
    }
    state.save_secret(&account.id, &secret)?;
    if let Some(cs) = input
        .client_secret
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        state.save_oauth_client_secret(secret_key, cs)?;
    }

    Ok(account)
}

#[tauri::command]
pub fn delete_account(state: State<'_, AppState>, account_id: String) -> Result<(), String> {
    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .delete_account(&account_id)
            .map_err(|e| e.to_string())?;
    }
    state.delete_secret(&account_id)?;
    Ok(())
}

#[tauri::command]
pub fn update_account_signature(
    state: State<'_, AppState>,
    account_id: String,
    signature: String,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .update_account_signature(&account_id, &signature)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sync_account(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
) -> Result<SyncReport, String> {
    let (account, had_messages_before, notifications_enabled) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let account = store
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?;
        let had = store
            .list_folders(&account_id)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|f| f.total_count > 0);
        let notif = store
            .get_setting("notifications_enabled")
            .map_err(|e| e.to_string())?
            .map(|v| v != "false")
            .unwrap_or(true);
        (account, had, notif)
    };

    let secret = state.ensure_fresh_secret(&account).await?;
    let sync_store =
        kbox_core::storage::MailStore::open(state.db_path()).map_err(|e| e.to_string())?;
    let report = core_sync_account(sync_store, &account, &secret, 30)
        .await
        .map_err(|e| e.to_string())?;

    if had_messages_before && report.messages_added > 0 && notifications_enabled {
        let suffix = if report.messages_added == 1 { "" } else { "s" };
        let body = format!(
            "{} new message{suffix} for {}",
            report.messages_added, account.email
        );
        let _ = app.notification().builder().title("KBox").body(body).show();
    }

    Ok(report)
}

#[tauri::command]
pub async fn sync_folder(
    state: State<'_, AppState>,
    account_id: String,
    folder_id: String,
) -> Result<usize, String> {
    let account = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?
    };

    let secret = state.ensure_fresh_secret(&account).await?;
    let sync_store =
        kbox_core::storage::MailStore::open(state.db_path()).map_err(|e| e.to_string())?;
    core_sync_folder(sync_store, &account, &secret, &folder_id, 30)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_account_password(
    state: State<'_, AppState>,
    account_id: String,
    password: String,
) -> Result<(), String> {
    if password.is_empty() {
        return Err("Password cannot be empty.".to_string());
    }
    let account = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store
            .list_accounts()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?
    };
    let secret = AccountSecret::Password {
        imap_password: password.clone(),
        smtp_password: password,
    };
    test_imap_connection(&account, &secret)
        .await
        .map_err(|e| e.to_string())?;
    state.save_secret(&account_id, &secret)?;
    Ok(())
}
