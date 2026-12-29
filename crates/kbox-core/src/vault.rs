// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};

use klpod221_vault::VaultFile;

use crate::error::Result;
use crate::models::AccountSecret;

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
        vault.set_raw("__oauth_secret_gmail", "g-secret-456").unwrap();

        // Confirm plaintext secrets are not written to disk.
        let disk = fs::read_to_string(&vault_path).unwrap();
        assert!(!disk.contains("imap-app-password"));
        assert!(!disk.contains("refresh-abc"));
        assert!(!disk.contains("g-secret-456"));

        let reopened = CredentialVault::open_or_create(&vault_path, "test-master-pw").unwrap();
        assert_eq!(reopened.load_secret("acc-1").unwrap(), Some(secret));
        assert_eq!(reopened.load_secret("acc-2").unwrap(), Some(oauth));
        assert_eq!(reopened.get_raw("__oauth_secret_gmail"), Some("g-secret-456"));
        assert_eq!(reopened.load_secret("missing").unwrap(), None);

        let mut mutable = reopened;
        mutable.delete_secret("acc-1").unwrap();
        mutable.remove_raw("__oauth_secret_gmail").unwrap();
        let after_delete = CredentialVault::open_or_create(&vault_path, "test-master-pw").unwrap();
        assert_eq!(after_delete.load_secret("acc-1").unwrap(), None);
        assert_eq!(after_delete.get_raw("__oauth_secret_gmail"), None);
        assert!(after_delete.load_secret("acc-2").unwrap().is_some());
    }
}
