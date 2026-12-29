// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use kbox_core::models::{Account, AccountSecret, AuthKind};
use kbox_core::oauth::{OAuthProvider, refresh_access_token};
use kbox_core::storage::MailStore;
use kbox_core::vault::CredentialVault;
use uuid::Uuid;

pub const VAULT_KEY_GMAIL_SECRET: &str = "__oauth_secret_gmail";
pub const VAULT_KEY_OUTLOOK_SECRET: &str = "__oauth_secret_outlook";

pub struct AppState {
    pub store: Mutex<MailStore>,
    db_path: PathBuf,
    vault_path: PathBuf,
    vault_key: String,
    vault_lock: Mutex<()>,
}

impl AppState {
    pub fn new(store: MailStore, data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let key_path = data_dir.join(".vault.key");
        let vault_key = load_or_create_vault_key(&key_path)?;
        let db_path = data_dir.join("kbox.db");
        let vault_path = data_dir.join("credentials.vault.json");
        Ok(Self {
            store: Mutex::new(store),
            db_path,
            vault_path,
            vault_key,
            vault_lock: Mutex::new(()),
        })
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn save_secret(&self, account_id: &str, secret: &AccountSecret) -> Result<(), String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let mut vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        vault
            .save_secret(account_id, secret)
            .map_err(|e| e.to_string())
    }

    pub fn load_secret(&self, account_id: &str) -> Result<Option<AccountSecret>, String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        vault.load_secret(account_id).map_err(|e| e.to_string())
    }

    pub fn delete_secret(&self, account_id: &str) -> Result<(), String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let mut vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        vault.delete_secret(account_id).map_err(|e| e.to_string())
    }

    pub fn save_oauth_client_secret(&self, key: &str, secret: &str) -> Result<(), String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let mut vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        let trimmed = secret.trim();
        if trimmed.is_empty() {
            vault.remove_raw(key).map_err(|e| e.to_string())
        } else {
            vault.set_raw(key, trimmed).map_err(|e| e.to_string())
        }
    }

    pub fn load_oauth_client_secret(&self, key: &str) -> Result<String, String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        Ok(vault.get_raw(key).unwrap_or("").to_string())
    }

    pub async fn ensure_fresh_secret(&self, account: &Account) -> Result<AccountSecret, String> {
        let secret = self
            .load_secret(&account.id)?
            .ok_or_else(|| format!("missing credentials for {}", account.email))?;

        match &secret {
            AccountSecret::Password { .. } => Ok(secret),
            AccountSecret::OAuth2 {
                refresh_token,
                expires_at_unix,
                ..
            } => {
                let now = Utc::now().timestamp();
                if *expires_at_unix > now + 60 {
                    return Ok(secret);
                }

                let (provider, setting_key, env_key, secret_key) = match account.auth_kind {
                    AuthKind::OAuth2Gmail => (
                        OAuthProvider::Gmail,
                        "gmail_client_id",
                        "KBOX_GMAIL_CLIENT_ID",
                        VAULT_KEY_GMAIL_SECRET,
                    ),
                    AuthKind::OAuth2Outlook => (
                        OAuthProvider::Outlook,
                        "outlook_client_id",
                        "KBOX_OUTLOOK_CLIENT_ID",
                        VAULT_KEY_OUTLOOK_SECRET,
                    ),
                    AuthKind::ImapPassword => return Ok(secret),
                };

                let client_id = {
                    let store = self.store.lock().map_err(|e| e.to_string())?;
                    store
                        .get_setting(setting_key)
                        .map_err(|e| e.to_string())?
                        .filter(|s| !s.trim().is_empty())
                        .or_else(|| std::env::var(env_key).ok().filter(|s| !s.trim().is_empty()))
                        .ok_or_else(|| {
                            format!("missing OAuth Client ID for {setting_key} (set in Settings)")
                        })?
                };
                let saved_secret = self.load_oauth_client_secret(secret_key)?;
                let client_secret = (!saved_secret.trim().is_empty()).then_some(saved_secret.as_str());

                let token = refresh_access_token(provider, &client_id, client_secret, refresh_token)
                    .await
                    .map_err(|e| e.to_string())?;
                let refreshed = AccountSecret::OAuth2 {
                    access_token: token.access_token,
                    refresh_token: token
                        .refresh_token
                        .unwrap_or_else(|| refresh_token.clone()),
                    expires_at_unix: Utc::now().timestamp() + token.expires_in,
                };
                self.save_secret(&account.id, &refreshed)?;
                Ok(refreshed)
            }
        }
    }
}

fn load_or_create_vault_key(key_path: &Path) -> Result<String, String> {
    if key_path.exists() {
        let key = fs::read_to_string(key_path).map_err(|e| e.to_string())?;
        let trimmed = key.trim().to_string();
        if !trimmed.is_empty() {
            return Ok(trimmed);
        }
    }
    let key = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    fs::write(key_path, &key).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(key_path, fs::Permissions::from_mode(0o600));
    }
    Ok(key)
}
