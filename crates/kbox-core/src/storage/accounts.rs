// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::params;

use crate::error::Result;
use crate::models::{Account, AccountProvider, AuthKind, Folder, FolderRole};
use crate::storage::MailStore;

impl MailStore {
    pub fn upsert_account(&self, account: &Account) -> Result<()> {
        self.conn().execute(
            "INSERT INTO accounts (
                id, email, display_name, provider, auth_kind,
                imap_host, imap_port, imap_tls,
                smtp_host, smtp_port, smtp_tls,
                signature, oauth_app_id, password_id, avatar_url, created_at_unix
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
            ON CONFLICT(id) DO UPDATE SET
                email = excluded.email,
                display_name = excluded.display_name,
                provider = excluded.provider,
                auth_kind = excluded.auth_kind,
                imap_host = excluded.imap_host,
                imap_port = excluded.imap_port,
                imap_tls = excluded.imap_tls,
                smtp_host = excluded.smtp_host,
                smtp_port = excluded.smtp_port,
                smtp_tls = excluded.smtp_tls,
                signature = excluded.signature,
                oauth_app_id = excluded.oauth_app_id,
                password_id = excluded.password_id,
                avatar_url = COALESCE(excluded.avatar_url, accounts.avatar_url)",
            params![
                account.id,
                account.email,
                account.display_name,
                account.provider.as_str(),
                account.auth_kind.as_str(),
                account.imap_host,
                account.imap_port,
                account.imap_tls as i32,
                account.smtp_host,
                account.smtp_port,
                account.smtp_tls as i32,
                account.signature,
                account.oauth_app_id,
                account.password_id,
                account.avatar_url,
                account.created_at_unix,
            ],
        )?;
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, email, display_name, provider, auth_kind,
                    imap_host, imap_port, imap_tls,
                    smtp_host, smtp_port, smtp_tls,
                    signature, oauth_app_id, password_id, avatar_url, created_at_unix
             FROM accounts
             ORDER BY created_at_unix ASC, email ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let provider: String = row.get(3)?;
            let auth_kind: String = row.get(4)?;
            Ok(Account {
                id: row.get(0)?,
                email: row.get(1)?,
                display_name: row.get(2)?,
                provider: AccountProvider::from_db(&provider),
                auth_kind: AuthKind::from_db(&auth_kind),
                imap_host: row.get(5)?,
                imap_port: row.get(6)?,
                imap_tls: row.get::<_, i32>(7)? != 0,
                smtp_host: row.get(8)?,
                smtp_port: row.get(9)?,
                smtp_tls: row.get::<_, i32>(10)? != 0,
                signature: row.get(11)?,
                oauth_app_id: row.get(12)?,
                password_id: row.get(13)?,
                avatar_url: row.get(14)?,
                created_at_unix: row.get(15)?,
            })
        })?;
        let mut accounts = Vec::new();
        for row in rows {
            accounts.push(row?);
        }
        Ok(accounts)
    }

    pub fn delete_account(&self, account_id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM accounts WHERE id = ?1", params![account_id])?;
        Ok(())
    }

    pub fn update_account_signature(&self, account_id: &str, signature: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE accounts SET signature = ?1 WHERE id = ?2",
            params![signature, account_id],
        )?;
        Ok(())
    }

    pub fn update_account_display_name(
        &self,
        account_id: &str,
        display_name: &str,
    ) -> Result<()> {
        self.conn().execute(
            "UPDATE accounts SET display_name = ?1 WHERE id = ?2",
            params![display_name.trim(), account_id],
        )?;
        Ok(())
    }

    pub fn update_account_avatar(
        &self,
        account_id: &str,
        avatar_url: Option<&str>,
    ) -> Result<()> {
        self.conn().execute(
            "UPDATE accounts SET avatar_url = ?1 WHERE id = ?2",
            params![avatar_url, account_id],
        )?;
        Ok(())
    }

    pub fn update_account_credential_link(
        &self,
        account_id: &str,
        oauth_app_id: Option<&str>,
        password_id: Option<&str>,
    ) -> Result<()> {
        self.conn().execute(
            "UPDATE accounts SET oauth_app_id = ?1, password_id = ?2 WHERE id = ?3",
            params![oauth_app_id, password_id, account_id],
        )?;
        Ok(())
    }

    pub fn upsert_folder(&self, folder: &Folder) -> Result<()> {
        self.conn().execute(
            "INSERT INTO folders (
                id, account_id, remote_name, display_name, role, uid_validity, unread_count, total_count
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(account_id, remote_name) DO UPDATE SET
                display_name = excluded.display_name,
                role = excluded.role,
                uid_validity = excluded.uid_validity,
                unread_count = excluded.unread_count,
                total_count = excluded.total_count",
            params![
                folder.id,
                folder.account_id,
                folder.remote_name,
                folder.display_name,
                folder.role.as_str(),
                folder.uid_validity,
                folder.unread_count,
                folder.total_count,
            ],
        )?;
        Ok(())
    }

    /// Upserts folder metadata discovered via IMAP LIST without resetting existing counts or uid_validity.
    pub fn upsert_folder_discovered(&self, folder: &Folder) -> Result<()> {
        self.conn().execute(
            "INSERT INTO folders (
                id, account_id, remote_name, display_name, role, uid_validity, unread_count, total_count
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            ON CONFLICT(account_id, remote_name) DO UPDATE SET
                display_name = excluded.display_name,
                role = excluded.role",
            params![
                folder.id,
                folder.account_id,
                folder.remote_name,
                folder.display_name,
                folder.role.as_str(),
                folder.uid_validity,
                folder.unread_count,
                folder.total_count,
            ],
        )?;
        Ok(())
    }

    pub fn update_folder_uid_validity(&self, folder_id: &str, uid_validity: u32) -> Result<()> {
        self.conn().execute(
            "UPDATE folders SET uid_validity = ?1 WHERE id = ?2",
            params![uid_validity, folder_id],
        )?;
        Ok(())
    }

    pub fn list_folders(&self, account_id: &str) -> Result<Vec<Folder>> {
        let mut stmt = self.conn().prepare(
            "SELECT f.id, f.account_id, f.remote_name, f.display_name, f.role, f.uid_validity,
                    CASE WHEN EXISTS (SELECT 1 FROM messages m WHERE m.folder_id = f.id)
                         THEN (SELECT COUNT(*) FROM messages m WHERE m.folder_id = f.id AND m.is_read = 0)
                         ELSE f.unread_count END AS unread_count,
                    CASE WHEN EXISTS (SELECT 1 FROM messages m WHERE m.folder_id = f.id)
                         THEN (SELECT COUNT(*) FROM messages m WHERE m.folder_id = f.id)
                         ELSE f.total_count END AS total_count
             FROM folders f
             WHERE f.account_id = ?1
             ORDER BY
               CASE f.role
                 WHEN 'inbox' THEN 0
                 WHEN 'drafts' THEN 1
                 WHEN 'sent' THEN 2
                 WHEN 'archive' THEN 3
                 WHEN 'spam' THEN 4
                 WHEN 'trash' THEN 5
                 ELSE 6
               END,
               f.display_name ASC",
        )?;
        let rows = stmt.query_map(params![account_id], |row| {
            let role: String = row.get(4)?;
            Ok(Folder {
                id: row.get(0)?,
                account_id: row.get(1)?,
                remote_name: row.get(2)?,
                display_name: row.get(3)?,
                role: FolderRole::from_db(&role),
                uid_validity: row.get(5)?,
                unread_count: row.get(6)?,
                total_count: row.get(7)?,
            })
        })?;
        let mut folders = Vec::new();
        for row in rows {
            folders.push(row?);
        }
        Ok(folders)
    }

    pub fn refresh_folder_counts(&self, folder_id: &str) -> Result<()> {
        self.conn().execute(
            "UPDATE folders SET
                total_count = (SELECT COUNT(*) FROM messages WHERE folder_id = ?1),
                unread_count = (SELECT COUNT(*) FROM messages WHERE folder_id = ?1 AND is_read = 0)
             WHERE id = ?1",
            params![folder_id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Account;

    #[test]
    fn upsert_folder_discovered_preserves_counts() {
        let store = MailStore::open_in_memory().unwrap();
        let acc = Account {
            id: "acc-1".into(),
            email: "u@example.com".into(),
            display_name: "User".into(),
            provider: AccountProvider::Gmail,
            auth_kind: AuthKind::OAuth2Gmail,
            imap_host: "imap.gmail.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.gmail.com".into(),
            smtp_port: 465,
            smtp_tls: true,
            signature: String::new(),
            oauth_app_id: None,
            password_id: None,
            avatar_url: None,
            created_at_unix: 1,
        };
        store.upsert_account(&acc).unwrap();

        let initial = Folder {
            id: "acc-1:Sent".into(),
            account_id: "acc-1".into(),
            remote_name: "Sent".into(),
            display_name: "Sent Mail".into(),
            role: FolderRole::Sent,
            uid_validity: 42,
            unread_count: 3,
            total_count: 25,
        };
        store.upsert_folder(&initial).unwrap();

        let rediscovered = Folder {
            id: "acc-1:Sent".into(),
            account_id: "acc-1".into(),
            remote_name: "Sent".into(),
            display_name: "Sent".into(),
            role: FolderRole::Sent,
            uid_validity: 0,
            unread_count: 0,
            total_count: 0,
        };
        store.upsert_folder_discovered(&rediscovered).unwrap();

        let folders = store.list_folders("acc-1").unwrap();
        assert_eq!(folders.len(), 1);
        assert_eq!(folders[0].display_name, "Sent");
        assert_eq!(folders[0].uid_validity, 42);
        assert_eq!(folders[0].unread_count, 3);
        assert_eq!(folders[0].total_count, 25);
    }
}
