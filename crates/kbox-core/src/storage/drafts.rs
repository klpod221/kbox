// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::params;

use crate::error::Result;
use crate::models::Draft;
use crate::storage::MailStore;

impl MailStore {
    pub fn upsert_draft(&self, draft: &Draft) -> Result<()> {
        let to_json = serde_json::to_string(&draft.to)?;
        let cc_json = serde_json::to_string(&draft.cc)?;
        let bcc_json = serde_json::to_string(&draft.bcc)?;
        self.conn().execute(
            "INSERT INTO drafts (
                id, account_id, to_json, cc_json, bcc_json,
                subject, body_text, body_html, in_reply_to, references_hdr, updated_at_unix
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(id) DO UPDATE SET
                to_json = excluded.to_json,
                cc_json = excluded.cc_json,
                bcc_json = excluded.bcc_json,
                subject = excluded.subject,
                body_text = excluded.body_text,
                body_html = excluded.body_html,
                in_reply_to = excluded.in_reply_to,
                references_hdr = excluded.references_hdr,
                updated_at_unix = excluded.updated_at_unix",
            params![
                draft.id,
                draft.account_id,
                to_json,
                cc_json,
                bcc_json,
                draft.subject,
                draft.body_text,
                draft.body_html,
                draft.in_reply_to,
                draft.references,
                draft.updated_at_unix,
            ],
        )?;
        Ok(())
    }

    pub fn list_drafts(&self, account_id: &str) -> Result<Vec<Draft>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, account_id, to_json, cc_json, bcc_json,
                    subject, body_text, body_html, in_reply_to, references_hdr, updated_at_unix
             FROM drafts
             WHERE account_id = ?1
             ORDER BY updated_at_unix DESC",
        )?;
        let rows = stmt.query_map(params![account_id], |row| {
            let to_json: String = row.get(2)?;
            let cc_json: String = row.get(3)?;
            let bcc_json: String = row.get(4)?;
            Ok(Draft {
                id: row.get(0)?,
                account_id: row.get(1)?,
                to: serde_json::from_str(&to_json).unwrap_or_default(),
                cc: serde_json::from_str(&cc_json).unwrap_or_default(),
                bcc: serde_json::from_str(&bcc_json).unwrap_or_default(),
                subject: row.get(5)?,
                body_text: row.get(6)?,
                body_html: row.get(7)?,
                in_reply_to: row.get(8)?,
                references: row.get(9)?,
                updated_at_unix: row.get(10)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_draft(&self, draft_id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM drafts WHERE id = ?1", params![draft_id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Account, AccountProvider, AuthKind};

    #[test]
    fn drafts_crud_round_trip() {
        let store = MailStore::open_in_memory().unwrap();
        store
            .upsert_account(&Account {
                id: "acc-1".into(),
                email: "me@example.com".into(),
                display_name: "Me".into(),
                provider: AccountProvider::Custom,
                auth_kind: AuthKind::ImapPassword,
                imap_host: "imap.example.com".into(),
                imap_port: 993,
                imap_tls: true,
                smtp_host: "smtp.example.com".into(),
                smtp_port: 465,
                smtp_tls: true,
                signature: String::new(),
                oauth_app_id: None,
                password_id: None,
                avatar_url: None,
                created_at_unix: 10,
            })
            .unwrap();

        let mut draft = Draft {
            id: "draft-1".into(),
            account_id: "acc-1".into(),
            to: vec!["bob@example.com".into()],
            cc: vec![],
            bcc: vec![],
            subject: "Hello".into(),
            body_text: "Initial".into(),
            body_html: None,
            in_reply_to: None,
            references: None,
            updated_at_unix: 100,
        };
        store.upsert_draft(&draft).unwrap();
        assert_eq!(store.list_drafts("acc-1").unwrap().len(), 1);

        draft.body_text = "Updated".into();
        draft.updated_at_unix = 200;
        store.upsert_draft(&draft).unwrap();
        let list = store.list_drafts("acc-1").unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].body_text, "Updated");

        store.delete_draft("draft-1").unwrap();
        assert!(store.list_drafts("acc-1").unwrap().is_empty());
    }
}
