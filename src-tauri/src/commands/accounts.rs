// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use chrono::Utc;
use kbox_core::imap::{
    SyncReport, backfill_folder_headers_with_progress, sync_account_with_progress,
    sync_folder_with_progress, test_imap_connection,
};
use kbox_core::models::{Account, AccountProvider, AccountSecret, AuthKind, Contact, Folder};
use kbox_core::oauth::{
    LoopbackServer, OAuthProvider, build_authorize_url, exchange_code, fetch_account_avatar,
    generate_pkce_pair,
};
use kbox_core::presets::{ProviderPreset, all_provider_presets};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::state::{
    AppState, VAULT_KEY_GMAIL_SECRET, VAULT_KEY_OUTLOOK_SECRET, oauth_app_secret_key,
    saved_password_secret_key,
};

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
    #[serde(default)]
    pub password_id: Option<String>,
    #[serde(default)]
    pub save_password_as: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct StartOAuthAccountInput {
    pub email: String,
    pub display_name: String,
    pub provider: OAuthProvider,
    #[serde(default)]
    pub oauth_app_id: Option<String>,
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: Option<String>,
    #[serde(default)]
    pub save_app_name: Option<String>,
}

fn build_imap_account(
    id: String,
    input: &AddImapAccountInput,
    password_id: Option<String>,
) -> Account {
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
        oauth_app_id: None,
        password_id,
        avatar_url: None,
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
pub async fn test_account_connection(
    state: State<'_, AppState>,
    input: AddImapAccountInput,
) -> Result<usize, String> {
    let pw = if let Some(pw_id) = input.password_id.as_deref().filter(|s| !s.trim().is_empty()) {
        state
            .load_raw_secret(&saved_password_secret_key(pw_id))?
            .ok_or_else(|| "Selected saved password not found in vault.".to_string())?
    } else {
        input.password.clone()
    };
    let account = build_imap_account("test".to_string(), &input, input.password_id.clone());
    let secret = AccountSecret::Password {
        imap_password: pw.clone(),
        smtp_password: pw,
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
    let (pw, mut linked_password_id) =
        if let Some(pw_id) = input.password_id.as_deref().filter(|s| !s.trim().is_empty()) {
            let saved = state
                .load_raw_secret(&saved_password_secret_key(pw_id))?
                .ok_or_else(|| "Selected saved password not found in vault.".to_string())?;
            (saved, Some(pw_id.to_string()))
        } else {
            (input.password.clone(), None)
        };

    let account_id = Uuid::new_v4().to_string();
    let secret = AccountSecret::Password {
        imap_password: pw.clone(),
        smtp_password: pw.clone(),
    };
    let probe_account = build_imap_account(account_id.clone(), &input, None);

    test_imap_connection(&probe_account, &secret)
        .await
        .map_err(|e| e.to_string())?;

    if linked_password_id.is_none()
        && let Some(save_name) = input
            .save_password_as
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    {
        let new_pw_id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();
        {
            let store = state.store.lock().map_err(|e| e.to_string())?;
            store
                .upsert_saved_password(
                    &new_pw_id,
                    save_name,
                    input.email.trim(),
                    input.provider,
                    now,
                )
                .map_err(|e| e.to_string())?;
        }
        state.save_raw_secret(&saved_password_secret_key(&new_pw_id), &pw)?;
        linked_password_id = Some(new_pw_id);
    }

    let mut account = build_imap_account(account_id, &input, linked_password_id);
    account.avatar_url = fetch_account_avatar(&account, &secret, None).await;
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
    let (client_id, client_secret, linked_app_id) = if let Some(app_id) = input
        .oauth_app_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let meta = {
            let store = state.store.lock().map_err(|e| e.to_string())?;
            store
                .get_oauth_app(app_id)
                .map_err(|e| e.to_string())?
                .ok_or_else(|| "Selected OAuth2 app not found.".to_string())?
        };
        let sec = state.load_raw_secret(&oauth_app_secret_key(app_id))?;
        (meta.client_id, sec, Some(app_id.to_string()))
    } else {
        let cid = input.client_id.trim().to_string();
        if cid.is_empty() {
            return Err("OAuth Client ID is required".to_string());
        }
        let sec = input
            .client_secret
            .clone()
            .filter(|s| !s.trim().is_empty());
        (cid, sec, None)
    };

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
        client_secret.as_deref(),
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

    let final_oauth_app_id = if let Some(existing_id) = linked_app_id {
        Some(existing_id)
    } else if let Some(app_name) = input
        .save_app_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let new_app_id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();
        {
            let store = state.store.lock().map_err(|e| e.to_string())?;
            store
                .upsert_oauth_app(&new_app_id, app_name, input.provider, &client_id, now)
                .map_err(|e| e.to_string())?;
        }
        if let Some(cs) = client_secret.as_deref() {
            state.save_raw_secret(&oauth_app_secret_key(&new_app_id), cs)?;
        }
        Some(new_app_id)
    } else {
        None
    };

    let mut account = Account {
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
        oauth_app_id: final_oauth_app_id,
        password_id: None,
        avatar_url: None,
        created_at_unix: Utc::now().timestamp(),
    };

    let secret = AccountSecret::OAuth2 {
        access_token: token.access_token,
        refresh_token: token.refresh_token.unwrap_or_default(),
        expires_at_unix: Utc::now().timestamp() + token.expires_in,
    };

    account.avatar_url = fetch_account_avatar(
        &account,
        &secret,
        Some((&client_id, client_secret.as_deref())),
    )
    .await;

    {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        store.upsert_account(&account).map_err(|e| e.to_string())?;
        let _ = store.set_setting(setting_key, &client_id);
    }
    state.save_secret(&account.id, &secret)?;
    if let Some(cs) = client_secret.as_deref().filter(|s| !s.trim().is_empty()) {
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
pub fn update_account_display_name(
    state: State<'_, AppState>,
    account_id: String,
    display_name: String,
) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .update_account_display_name(&account_id, &display_name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sync_account(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
) -> Result<SyncReport, String> {
    let (account, had_messages_before, multi_account) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let all = store.list_accounts().map_err(|e| e.to_string())?;
        let multi = all.len() > 1;
        let account = all
            .into_iter()
            .find(|a| a.id == account_id)
            .ok_or_else(|| format!("account not found: {account_id}"))?;
        let had = store
            .list_folders(&account_id)
            .map_err(|e| e.to_string())?
            .iter()
            .any(|f| f.total_count > 0);
        (account, had, multi)
    };

    let secret = state.ensure_fresh_secret(&account).await?;
    if account.avatar_url.is_none() {
        let oauth_client = match account.auth_kind {
            AuthKind::OAuth2Outlook => state
                .resolve_oauth_client(OAuthProvider::Outlook, account.oauth_app_id.as_deref())
                .ok(),
            _ => None,
        };
        let oauth_ref = oauth_client
            .as_ref()
            .map(|(cid, csec)| (cid.as_str(), csec.as_deref()));
        if let Some(avatar_uri) = fetch_account_avatar(&account, &secret, oauth_ref).await
            && let Ok(store) = state.store.lock()
        {
            let _ = store.update_account_avatar(&account.id, Some(&avatar_uri));
        }
    }
    let sync_store =
        kbox_core::storage::MailStore::open(state.db_path()).map_err(|e| e.to_string())?;
    let report = sync_account_with_progress(sync_store, &account, &secret, 50, |progress| {
        let _ = app.emit("kbox:sync-progress", &progress);
    })
    .await
    .map_err(|e| e.to_string())?;

    if had_messages_before && !report.new_notices.is_empty() {
        crate::monitor::send_new_mail_notification(
            &app,
            &account.id,
            &account.email,
            multi_account,
            &report.new_notices,
        );
    }

    Ok(report)
}

#[tauri::command]
pub async fn sync_folder(
    app: AppHandle,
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
    sync_folder_with_progress(sync_store, &account, &secret, &folder_id, 50, |progress| {
        let _ = app.emit("kbox:sync-progress", &progress);
    })
    .await
    .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SyncOlderResult {
    pub added: usize,
    pub has_more: bool,
}

#[tauri::command]
pub async fn sync_older_messages(
    app: AppHandle,
    state: State<'_, AppState>,
    account_id: String,
    folder_id: String,
    limit: Option<u32>,
) -> Result<SyncOlderResult, String> {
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
    let (added, has_more) = backfill_folder_headers_with_progress(
        sync_store,
        &account,
        &secret,
        &folder_id,
        0,
        limit.unwrap_or(100),
        |progress| {
            let _ = app.emit("kbox:sync-progress", &progress);
        },
    )
    .await
    .map_err(|e| e.to_string())?;

    Ok(SyncOlderResult { added, has_more })
}

#[tauri::command]
pub fn search_contacts(
    state: State<'_, AppState>,
    query: String,
    limit: Option<u32>,
) -> Result<Vec<Contact>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store
        .search_contacts(&query, limit.unwrap_or(10))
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
