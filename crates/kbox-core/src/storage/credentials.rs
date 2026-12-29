// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::{OptionalExtension, params};

use crate::error::Result;
use crate::models::{AccountProvider, OAuthAppMeta, SavedPasswordMeta};
use crate::oauth::OAuthProvider;
use crate::storage::MailStore;

fn oauth_provider_str(p: OAuthProvider) -> &'static str {
    match p {
        OAuthProvider::Gmail => "gmail",
        OAuthProvider::Outlook => "outlook",
    }
}

fn oauth_provider_from_db(s: &str) -> OAuthProvider {
    match s {
        "outlook" => OAuthProvider::Outlook,
        _ => OAuthProvider::Gmail,
    }
}

impl MailStore {
    pub fn upsert_oauth_app(
        &self,
        id: &str,
        name: &str,
        provider: OAuthProvider,
        client_id: &str,
        now_unix: i64,
    ) -> Result<()> {
        self.conn().execute(
            "INSERT INTO oauth_apps (id, name, provider, client_id, created_at_unix, updated_at_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 provider = excluded.provider,
                 client_id = excluded.client_id,
                 updated_at_unix = excluded.updated_at_unix",
            params![id, name, oauth_provider_str(provider), client_id, now_unix],
        )?;
        Ok(())
    }

    pub fn list_oauth_apps(&self) -> Result<Vec<OAuthAppMeta>> {
        let mut stmt = self.conn().prepare(
            "SELECT o.id, o.name, o.provider, o.client_id,
                    (SELECT COUNT(*) FROM accounts a WHERE a.oauth_app_id = o.id),
                    o.created_at_unix, o.updated_at_unix
             FROM oauth_apps o
             ORDER BY o.provider ASC, o.name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let provider: String = row.get(2)?;
            Ok(OAuthAppMeta {
                id: row.get(0)?,
                name: row.get(1)?,
                provider: oauth_provider_from_db(&provider),
                client_id: row.get(3)?,
                has_secret: false,
                usage_count: row.get::<_, i64>(4)? as u32,
                created_at_unix: row.get(5)?,
                updated_at_unix: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get_oauth_app(&self, id: &str) -> Result<Option<OAuthAppMeta>> {
        let row = self
            .conn()
            .query_row(
                "SELECT o.id, o.name, o.provider, o.client_id,
                        (SELECT COUNT(*) FROM accounts a WHERE a.oauth_app_id = o.id),
                        o.created_at_unix, o.updated_at_unix
                 FROM oauth_apps o
                 WHERE o.id = ?1",
                params![id],
                |row| {
                    let provider: String = row.get(2)?;
                    Ok(OAuthAppMeta {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        provider: oauth_provider_from_db(&provider),
                        client_id: row.get(3)?,
                        has_secret: false,
                        usage_count: row.get::<_, i64>(4)? as u32,
                        created_at_unix: row.get(5)?,
                        updated_at_unix: row.get(6)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn delete_oauth_app(&self, id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM oauth_apps WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn upsert_saved_password(
        &self,
        id: &str,
        name: &str,
        username_hint: &str,
        provider: AccountProvider,
        now_unix: i64,
    ) -> Result<()> {
        self.conn().execute(
            "INSERT INTO saved_passwords (id, name, username_hint, provider, created_at_unix, updated_at_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 username_hint = excluded.username_hint,
                 provider = excluded.provider,
                 updated_at_unix = excluded.updated_at_unix",
            params![id, name, username_hint, provider.as_str(), now_unix],
        )?;
        Ok(())
    }

    pub fn list_saved_passwords(&self) -> Result<Vec<SavedPasswordMeta>> {
        let mut stmt = self.conn().prepare(
            "SELECT p.id, p.name, p.username_hint, p.provider,
                    (SELECT COUNT(*) FROM accounts a WHERE a.password_id = p.id),
                    p.created_at_unix, p.updated_at_unix
             FROM saved_passwords p
             ORDER BY p.name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let provider: String = row.get(3)?;
            Ok(SavedPasswordMeta {
                id: row.get(0)?,
                name: row.get(1)?,
                username_hint: row.get(2)?,
                provider: AccountProvider::from_db(&provider),
                usage_count: row.get::<_, i64>(4)? as u32,
                created_at_unix: row.get(5)?,
                updated_at_unix: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get_saved_password(&self, id: &str) -> Result<Option<SavedPasswordMeta>> {
        let row = self
            .conn()
            .query_row(
                "SELECT p.id, p.name, p.username_hint, p.provider,
                        (SELECT COUNT(*) FROM accounts a WHERE a.password_id = p.id),
                        p.created_at_unix, p.updated_at_unix
                 FROM saved_passwords p
                 WHERE p.id = ?1",
                params![id],
                |row| {
                    let provider: String = row.get(3)?;
                    Ok(SavedPasswordMeta {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        username_hint: row.get(2)?,
                        provider: AccountProvider::from_db(&provider),
                        usage_count: row.get::<_, i64>(4)? as u32,
                        created_at_unix: row.get(5)?,
                        updated_at_unix: row.get(6)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn delete_saved_password(&self, id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM saved_passwords WHERE id = ?1", params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Account, AuthKind};

    #[test]
    fn oauth_apps_and_saved_passwords_track_usage_and_clear_on_delete() {
        let store = MailStore::open_in_memory().unwrap();
        store
            .upsert_oauth_app("oa-1", "Personal Gmail App", OAuthProvider::Gmail, "cid-1", 100)
            .unwrap();
        store
            .upsert_saved_password(
                "pw-1",
                "Work App Password",
                "me@work.com",
                AccountProvider::Fastmail,
                100,
            )
            .unwrap();

        store
            .upsert_account(&Account {
                id: "acc-1".into(),
                email: "me@gmail.com".into(),
                display_name: "Me".into(),
                provider: AccountProvider::Gmail,
                auth_kind: AuthKind::OAuth2Gmail,
                imap_host: "imap.gmail.com".into(),
                imap_port: 993,
                imap_tls: true,
                smtp_host: "smtp.gmail.com".into(),
                smtp_port: 465,
                smtp_tls: true,
                signature: String::new(),
                oauth_app_id: Some("oa-1".into()),
                password_id: None,
                avatar_url: None,
                created_at_unix: 110,
            })
            .unwrap();
        store
            .upsert_account(&Account {
                id: "acc-2".into(),
                email: "me@work.com".into(),
                display_name: "Work".into(),
                provider: AccountProvider::Fastmail,
                auth_kind: AuthKind::ImapPassword,
                imap_host: "imap.fastmail.com".into(),
                imap_port: 993,
                imap_tls: true,
                smtp_host: "smtp.fastmail.com".into(),
                smtp_port: 465,
                smtp_tls: true,
                signature: String::new(),
                oauth_app_id: None,
                password_id: Some("pw-1".into()),
                avatar_url: None,
                created_at_unix: 120,
            })
            .unwrap();

        let apps = store.list_oauth_apps().unwrap();
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].usage_count, 1);

        let pws = store.list_saved_passwords().unwrap();
        assert_eq!(pws.len(), 1);
        assert_eq!(pws[0].usage_count, 1);

        store.delete_oauth_app("oa-1").unwrap();
        store.delete_saved_password("pw-1").unwrap();

        let accounts = store.list_accounts().unwrap();
        assert_eq!(accounts[0].oauth_app_id, None);
        assert_eq!(accounts[1].password_id, None);
    }
}
