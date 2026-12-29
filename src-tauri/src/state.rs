// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Utc;
use kbox_core::models::{Account, AccountSecret, AuthKind};
use kbox_core::oauth::{OAuthProvider, refresh_access_token};
use kbox_core::storage::MailStore;
use kbox_core::vault::{CredentialVault, VaultBackend, load_or_create_master_password};
use uuid::Uuid;

pub const KEYCHAIN_SERVICE: &str = "com.klpod221.kbox";
pub const KEYCHAIN_ACCOUNT: &str = "master-key";
pub const VAULT_KEY_GMAIL_SECRET: &str = "__oauth_secret_gmail";
pub const VAULT_KEY_OUTLOOK_SECRET: &str = "__oauth_secret_outlook";

pub fn oauth_app_secret_key(app_id: &str) -> String {
    format!("oauth_app:{app_id}")
}

pub fn saved_password_secret_key(pw_id: &str) -> String {
    format!("saved_pw:{pw_id}")
}

pub struct AppState {
    pub store: Mutex<MailStore>,
    db_path: PathBuf,
    vault_path: PathBuf,
    vault_key: String,
    vault_backend: VaultBackend,
    vault_lock: Mutex<()>,
}

impl AppState {
    pub fn new(store: MailStore, data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(data_dir).map_err(|e| e.to_string())?;
        let key_path = data_dir.join(".vault.key");
        let vault_path = data_dir.join("credentials.vault.json");
        let (vault_key, vault_backend) = load_or_create_master_password(
            KEYCHAIN_SERVICE,
            KEYCHAIN_ACCOUNT,
            &key_path,
            &vault_path,
        )
        .map_err(|e| e.to_string())?;
        let db_path = data_dir.join("kbox.db");
        Ok(Self {
            store: Mutex::new(store),
            db_path,
            vault_path,
            vault_key,
            vault_backend,
            vault_lock: Mutex::new(()),
        })
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn vault_backend(&self) -> VaultBackend {
        self.vault_backend
    }

    pub fn vault_secret_count(&self) -> Result<usize, String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        Ok(vault.secret_count())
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

    pub fn save_raw_secret(&self, key: &str, value: &str) -> Result<(), String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let mut vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        let trimmed = value.trim();
        if trimmed.is_empty() {
            vault.remove_raw(key).map_err(|e| e.to_string())
        } else {
            vault.set_raw(key, trimmed).map_err(|e| e.to_string())
        }
    }

    pub fn load_raw_secret(&self, key: &str) -> Result<Option<String>, String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        Ok(vault.get_raw(key).map(str::to_string))
    }

    pub fn delete_raw_secret(&self, key: &str) -> Result<(), String> {
        let _guard = self.vault_lock.lock().map_err(|e| e.to_string())?;
        let mut vault = CredentialVault::open_or_create(&self.vault_path, &self.vault_key)
            .map_err(|e| e.to_string())?;
        vault.remove_raw(key).map_err(|e| e.to_string())
    }

    pub fn save_oauth_client_secret(&self, key: &str, secret: &str) -> Result<(), String> {
        self.save_raw_secret(key, secret)
    }

    pub fn load_oauth_client_secret(&self, key: &str) -> Result<String, String> {
        Ok(self.load_raw_secret(key)?.unwrap_or_default())
    }

    /// Migrates legacy single-provider `gmail_client_id`/`outlook_client_id` settings
    /// into named `oauth_apps` rows on startup when none exist yet.
    pub fn migrate_legacy_oauth_settings(&self) {
        let pairs = [
            (
                OAuthProvider::Gmail,
                "Gmail OAuth App",
                "gmail_client_id",
                VAULT_KEY_GMAIL_SECRET,
            ),
            (
                OAuthProvider::Outlook,
                "Outlook OAuth App",
                "outlook_client_id",
                VAULT_KEY_OUTLOOK_SECRET,
            ),
        ];

        for (provider, default_name, setting_key, legacy_secret_key) in pairs {
            let client_id = {
                let Ok(store) = self.store.lock() else {
                    return;
                };
                let existing = store.list_oauth_apps().unwrap_or_default();
                if existing.iter().any(|a| a.provider == provider) {
                    continue;
                }
                store
                    .get_setting(setting_key)
                    .ok()
                    .flatten()
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            };
            if client_id.is_empty() {
                continue;
            }
            let app_id = Uuid::new_v4().to_string();
            let now = Utc::now().timestamp();
            if let Ok(store) = self.store.lock() {
                let _ = store.upsert_oauth_app(&app_id, default_name, provider, &client_id, now);
            }
            if let Ok(Some(sec)) = self.load_raw_secret(legacy_secret_key) {
                let _ = self.save_raw_secret(&oauth_app_secret_key(&app_id), &sec);
            }
        }
    }

    pub fn resolve_oauth_client(
        &self,
        provider: OAuthProvider,
        oauth_app_id: Option<&str>,
    ) -> Result<(String, Option<String>), String> {
        let (setting_key, env_key, legacy_secret_key) = match provider {
            OAuthProvider::Gmail => (
                "gmail_client_id",
                "KBOX_GMAIL_CLIENT_ID",
                VAULT_KEY_GMAIL_SECRET,
            ),
            OAuthProvider::Outlook => (
                "outlook_client_id",
                "KBOX_OUTLOOK_CLIENT_ID",
                VAULT_KEY_OUTLOOK_SECRET,
            ),
        };

        let (resolved_client_id, linked_app_id) = {
            let store = self.store.lock().map_err(|e| e.to_string())?;
            let linked = oauth_app_id
                .and_then(|id| store.get_oauth_app(id).ok().flatten())
                .or_else(|| {
                    store
                        .list_oauth_apps()
                        .ok()
                        .and_then(|apps| apps.into_iter().find(|a| a.provider == provider))
                });

            if let Some(app) = linked {
                (app.client_id, Some(app.id))
            } else {
                let legacy = store
                    .get_setting(setting_key)
                    .map_err(|e| e.to_string())?
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| std::env::var(env_key).ok().filter(|s| !s.trim().is_empty()))
                    .ok_or_else(|| {
                        format!(
                            "missing OAuth Client ID for {setting_key} (set in Settings → Credentials)"
                        )
                    })?;
                (legacy, None)
            }
        };

        let saved_secret = if let Some(app_id) = linked_app_id {
            self.load_raw_secret(&oauth_app_secret_key(&app_id))?
                .unwrap_or_default()
        } else {
            self.load_oauth_client_secret(legacy_secret_key)?
        };
        let client_secret = (!saved_secret.trim().is_empty()).then_some(saved_secret);
        Ok((resolved_client_id, client_secret))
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

                let provider = match account.auth_kind {
                    AuthKind::OAuth2Gmail => OAuthProvider::Gmail,
                    AuthKind::OAuth2Outlook => OAuthProvider::Outlook,
                    AuthKind::ImapPassword => return Ok(secret),
                };

                let (resolved_client_id, saved_secret) =
                    self.resolve_oauth_client(provider, account.oauth_app_id.as_deref())?;
                let client_secret = saved_secret.as_deref();

                let token =
                    refresh_access_token(provider, &resolved_client_id, client_secret, refresh_token)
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
