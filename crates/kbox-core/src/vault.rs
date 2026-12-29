// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};

use klpod221_vault::VaultFile;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::Result;
use crate::models::AccountSecret;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VaultBackend {
    OsKeychain,
    LocalKeyfile,
}

/// Loads or initializes the vault master key from the OS keychain, falling back
/// to a mode-`0600` local keyfile when no keyring service is available.
pub fn load_or_create_master_password(
    service: &str,
    account: &str,
    fallback_key_path: &Path,
) -> Result<(String, VaultBackend)> {
    match klpod221_vault::keychain::load_secret(service, account) {
        Ok(Some(existing)) if !existing.trim().is_empty() => {
            return Ok((existing.trim().to_string(), VaultBackend::OsKeychain));
        }
        Ok(None) => {
            let generated = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
            if klpod221_vault::keychain::store_secret(service, account, &generated).is_ok() {
                return Ok((generated, VaultBackend::OsKeychain));
            }
        }
        Ok(Some(_)) | Err(_) => {}
    }

    if fallback_key_path.exists() {
        let key = fs::read_to_string(fallback_key_path)?;
        let trimmed = key.trim().to_string();
        if !trimmed.is_empty() {
            return Ok((trimmed, VaultBackend::LocalKeyfile));
        }
    }

    if let Some(parent) = fallback_key_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let key = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    fs::write(fallback_key_path, &key)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(fallback_key_path, fs::Permissions::from_mode(0o600));
    }
    Ok((key, VaultBackend::LocalKeyfile))
}

/// Encrypted credential store backed by `klpod221-vault` (AES-256-GCM + Argon2id).
pub struct CredentialVault {
    path: PathBuf,
    password: String,
    inner: VaultFile,
}

impl CredentialVault {
    /// Opens an existing encrypted vault file or initializes a new empty one.
    pub fn open_or_create(path: impl AsRef<Path>, password: impl Into<String>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let password = password.into();
        let inner = if path.exists() {
            let json = fs::read_to_string(&path)?;
            VaultFile::from_encrypted_json(&json, &password)?
        } else {
            VaultFile::new()
        };

        Ok(Self {
            path,
            password,
            inner,
        })
    }

    pub fn save_secret(&mut self, account_id: &str, secret: &AccountSecret) -> Result<()> {
        let serialized = serde_json::to_string(secret)?;
        self.set_raw(account_id, &serialized)
    }

    pub fn load_secret(&self, account_id: &str) -> Result<Option<AccountSecret>> {
        match self.get_raw(account_id) {
            Some(raw) => Ok(Some(serde_json::from_str(raw)?)),
            None => Ok(None),
        }
    }

    pub fn delete_secret(&mut self, account_id: &str) -> Result<()> {
        self.remove_raw(account_id)
    }

    pub fn set_raw(&mut self, key: &str, value: &str) -> Result<()> {
        self.inner.set(key, value);
        self.persist()
    }

    pub fn get_raw(&self, key: &str) -> Option<&str> {
        self.inner.get(key)
    }

    pub fn remove_raw(&mut self, key: &str) -> Result<()> {
        if self.inner.remove(key).is_some() {
            self.persist()?;
        }
        Ok(())
    }

    pub fn secret_count(&self) -> usize {
        self.inner.secrets.len()
    }

    fn persist(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let encrypted = self.inner.to_encrypted_json(&self.password)?;
        fs::write(&self.path, encrypted)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn vault_save_load_delete_round_trip() {
        let dir = tempdir().unwrap();
        let vault_path = dir.path().join("credentials.vault.json");

        let mut vault = CredentialVault::open_or_create(&vault_path, "test-master-pw").unwrap();
        let secret = AccountSecret::Password {
            imap_password: "imap-app-password".to_string(),
            smtp_password: "smtp-app-password".to_string(),
        };
        vault.save_secret("acc-1", &secret).unwrap();

        let oauth = AccountSecret::OAuth2 {
            access_token: "access-xyz".to_string(),
            refresh_token: "refresh-abc".to_string(),
            expires_at_unix: 1_800_000_000,
        };
        vault.save_secret("acc-2", &oauth).unwrap();
        vault.set_raw("oauth_app:app-1", "g-secret-456").unwrap();
        assert_eq!(vault.secret_count(), 3);

        // Confirm plaintext secrets are not written to disk.
        let disk = fs::read_to_string(&vault_path).unwrap();
        assert!(!disk.contains("imap-app-password"));
        assert!(!disk.contains("refresh-abc"));
        assert!(!disk.contains("g-secret-456"));

        let reopened = CredentialVault::open_or_create(&vault_path, "test-master-pw").unwrap();
        assert_eq!(reopened.load_secret("acc-1").unwrap(), Some(secret));
        assert_eq!(reopened.load_secret("acc-2").unwrap(), Some(oauth));
        assert_eq!(reopened.get_raw("oauth_app:app-1"), Some("g-secret-456"));
        assert_eq!(reopened.load_secret("missing").unwrap(), None);

        let mut mutable = reopened;
        mutable.delete_secret("acc-1").unwrap();
        mutable.remove_raw("oauth_app:app-1").unwrap();
        let after_delete = CredentialVault::open_or_create(&vault_path, "test-master-pw").unwrap();
        assert_eq!(after_delete.load_secret("acc-1").unwrap(), None);
        assert_eq!(after_delete.get_raw("oauth_app:app-1"), None);
        assert_eq!(after_delete.secret_count(), 1);
        assert!(after_delete.load_secret("acc-2").unwrap().is_some());
    }
}
