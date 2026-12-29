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
/// When an existing vault file is present, verifies which candidate key unlocks
/// it and self-heals/migrates the working key into the OS keychain when possible.
pub fn load_or_create_master_password(
    service: &str,
    account: &str,
    fallback_key_path: &Path,
    vault_path: &Path,
) -> Result<(String, VaultBackend)> {
    resolve_master_password_with(
        fallback_key_path,
        vault_path,
        || match klpod221_vault::keychain::load_secret(service, account) {
            Ok(Some(existing)) => {
                let trimmed = existing.trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                }
            }
            Ok(None) | Err(_) => None,
        },
        |key| {
            if klpod221_vault::keychain::store_secret(service, account, key).is_err() {
                return false;
            }
            matches!(
                klpod221_vault::keychain::load_secret(service, account),
                Ok(Some(read_back)) if read_back.trim() == key
            )
        },
    )
}

fn write_fallback_keyfile(fallback_key_path: &Path, key: &str) -> Result<()> {
    if let Some(parent) = fallback_key_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(fallback_key_path, key)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(fallback_key_path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

fn resolve_master_password_with<FLoad, FStore>(
    fallback_key_path: &Path,
    vault_path: &Path,
    load_keychain: FLoad,
    store_keychain: FStore,
) -> Result<(String, VaultBackend)>
where
    FLoad: Fn() -> Option<String>,
    FStore: Fn(&str) -> bool,
{
    let keychain_key = load_keychain();
    let file_key = fs::read_to_string(fallback_key_path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if vault_path.exists() {
        if let Some(ref k) = keychain_key
            && CredentialVault::open_or_create(vault_path, k).is_ok()
        {
            return Ok((k.clone(), VaultBackend::OsKeychain));
        }

        if let Some(ref f) = file_key
            && CredentialVault::open_or_create(vault_path, f).is_ok()
        {
            let backend = if store_keychain(f) {
                VaultBackend::OsKeychain
            } else {
                VaultBackend::LocalKeyfile
            };
            return Ok((f.clone(), backend));
        }

        let probe_key = keychain_key.or(file_key).unwrap_or_default();
        let _ = CredentialVault::open_or_create(vault_path, probe_key)?;
        unreachable!("existing vault opened with a key that previously failed")
    }

    if let Some(k) = keychain_key {
        return Ok((k, VaultBackend::OsKeychain));
    }

    if let Some(f) = file_key {
        let backend = if store_keychain(&f) {
            VaultBackend::OsKeychain
        } else {
            VaultBackend::LocalKeyfile
        };
        return Ok((f, backend));
    }

    let generated = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    if store_keychain(&generated) {
        return Ok((generated, VaultBackend::OsKeychain));
    }

    write_fallback_keyfile(fallback_key_path, &generated)?;
    Ok((generated, VaultBackend::LocalKeyfile))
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

    #[test]
    fn resolve_master_password_self_heals_mismatched_keychain() {
        let dir = tempdir().unwrap();
        let key_path = dir.path().join(".vault.key");
        let vault_path = dir.path().join("credentials.vault.json");

        // Vault was originally encrypted with the local keyfile.
        fs::write(&key_path, "legacy-file-key").unwrap();
        let mut vault = CredentialVault::open_or_create(&vault_path, "legacy-file-key").unwrap();
        vault.set_raw("k", "v").unwrap();

        let keychain = std::cell::RefCell::new(Some("wrong-keychain-key".to_string()));
        let (key, backend) = resolve_master_password_with(
            &key_path,
            &vault_path,
            || keychain.borrow().clone(),
            |new_key| {
                *keychain.borrow_mut() = Some(new_key.to_string());
                true
            },
        )
        .unwrap();

        assert_eq!(key, "legacy-file-key");
        assert_eq!(backend, VaultBackend::OsKeychain);
        assert_eq!(keychain.borrow().as_deref(), Some("legacy-file-key"));
    }

    #[test]
    fn resolve_master_password_migrates_keyfile_to_empty_keychain() {
        let dir = tempdir().unwrap();
        let key_path = dir.path().join(".vault.key");
        let vault_path = dir.path().join("credentials.vault.json");

        fs::write(&key_path, "migrated-key").unwrap();
        let mut vault = CredentialVault::open_or_create(&vault_path, "migrated-key").unwrap();
        vault.set_raw("k", "v").unwrap();

        let keychain = std::cell::RefCell::new(None::<String>);
        let (key, backend) = resolve_master_password_with(
            &key_path,
            &vault_path,
            || keychain.borrow().clone(),
            |new_key| {
                *keychain.borrow_mut() = Some(new_key.to_string());
                true
            },
        )
        .unwrap();

        assert_eq!(key, "migrated-key");
        assert_eq!(backend, VaultBackend::OsKeychain);
        assert_eq!(keychain.borrow().as_deref(), Some("migrated-key"));
    }

    #[test]
    fn resolve_master_password_prefers_matching_keychain() {
        let dir = tempdir().unwrap();
        let key_path = dir.path().join(".vault.key");
        let vault_path = dir.path().join("credentials.vault.json");

        let mut vault = CredentialVault::open_or_create(&vault_path, "kc-key").unwrap();
        vault.set_raw("k", "v").unwrap();

        let (key, backend) = resolve_master_password_with(
            &key_path,
            &vault_path,
            || Some("kc-key".to_string()),
            |_| panic!("should not overwrite working keychain key"),
        )
        .unwrap();

        assert_eq!(key, "kc-key");
        assert_eq!(backend, VaultBackend::OsKeychain);
    }

    #[test]
    fn resolve_master_password_fresh_install_keychain_and_fallback() {
        let dir = tempdir().unwrap();
        let key_path = dir.path().join(".vault.key");
        let vault_path = dir.path().join("credentials.vault.json");

        // Fresh install with working keychain.
        let stored = std::cell::RefCell::new(None::<String>);
        let (kc_key, kc_backend) = resolve_master_password_with(
            &key_path,
            &vault_path,
            || None,
            |k| {
                *stored.borrow_mut() = Some(k.to_string());
                true
            },
        )
        .unwrap();
        assert_eq!(kc_backend, VaultBackend::OsKeychain);
        assert_eq!(stored.borrow().as_deref(), Some(kc_key.as_str()));
        assert!(!key_path.exists());

        // Fresh install when keychain fails falls back to local keyfile.
        let (fb_key, fb_backend) =
            resolve_master_password_with(&key_path, &vault_path, || None, |_| false).unwrap();
        assert_eq!(fb_backend, VaultBackend::LocalKeyfile);
        assert!(key_path.exists());
        assert_eq!(fs::read_to_string(&key_path).unwrap().trim(), fb_key);
    }
}
