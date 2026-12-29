// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::types::Value;

use crate::error::Result;
use crate::models::{MessageSummary, SearchQuery};
use crate::storage::MailStore;

fn build_fts_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|t| t.replace('"', ""))
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}

impl MailStore {
    pub fn search_messages(&self, query: &SearchQuery) -> Result<Vec<MessageSummary>> {
        let mut sql = String::from(
            "SELECT m.id, m.account_id, m.folder_id, m.uid, m.message_id_header, m.thread_id,
                    m.subject, m.from_name, m.from_addr, m.date_unix, m.snippet,
                    m.is_read, m.is_starred, m.has_attachments
             FROM messages m",
        );
        let mut clauses = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(fts) = build_fts_query(&query.text) {
            sql.push_str(" INNER JOIN messages_fts ON messages_fts.rowid = m.rowid");
            clauses.push("messages_fts MATCH ?".to_string());
            values.push(Value::Text(fts));
        }

        if let Some(account_id) = &query.account_id {
            clauses.push("m.account_id = ?".to_string());
            values.push(Value::Text(account_id.clone()));
        }
        if let Some(folder_id) = &query.folder_id {
            clauses.push("m.folder_id = ?".to_string());
            values.push(Value::Text(folder_id.clone()));
        }
        if query.unread_only {
            clauses.push("m.is_read = 0".to_string());
        }
        if query.starred_only {
            clauses.push("m.is_starred = 1".to_string());
        }
        if query.has_attachments {
            clauses.push("m.has_attachments = 1".to_string());
        }

        if !clauses.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&clauses.join(" AND "));
        }

        let limit = if query.limit == 0 { 100 } else { query.limit };
        sql.push_str(" ORDER BY m.date_unix DESC, m.uid DESC LIMIT ? OFFSET ?");
        values.push(Value::Integer(i64::from(limit)));
        values.push(Value::Integer(i64::from(query.offset)));

        let mut stmt = self.conn().prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
            Ok(MessageSummary {
                id: row.get(0)?,
                account_id: row.get(1)?,
                folder_id: row.get(2)?,
                uid: row.get(3)?,
                message_id_header: row.get(4)?,
                thread_id: row.get(5)?,
                subject: row.get(6)?,
                from_name: row.get(7)?,
                from_addr: row.get(8)?,
                date_unix: row.get(9)?,
                snippet: row.get(10)?,
                is_read: row.get::<_, i32>(11)? != 0,
                is_starred: row.get::<_, i32>(12)? != 0,
                has_attachments: row.get::<_, i32>(13)? != 0,
            })
        })?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Account, AccountProvider, AuthKind, EmailAddress, Folder, FolderRole, MessageDetail};

    fn seed_store() -> MailStore {
        let store = MailStore::open_in_memory().unwrap();
        store
            .upsert_account(&Account {
                id: "acc-1".into(),
                email: "user@example.com".into(),
                display_name: "Demo User".into(),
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
                created_at_unix: 100,
            })
            .unwrap();
        store
            .upsert_folder(&Folder {
                id: "fld-inbox".into(),
                account_id: "acc-1".into(),
                remote_name: "INBOX".into(),
                display_name: "Inbox".into(),
                role: FolderRole::Inbox,
                uid_validity: 1,
                unread_count: 0,
                total_count: 0,
            })
            .unwrap();
        store
            .upsert_message(&MessageDetail {
                id: "msg-1".into(),
                account_id: "acc-1".into(),
                folder_id: "fld-inbox".into(),
                uid: 1,
                message_id_header: "<1@example.com>".into(),
                thread_id: "t-1".into(),
                subject: "Quarterly invoice update".into(),
                from_name: "Alice Billing".into(),
                from_addr: "alice@billing.io".into(),
                to: vec![EmailAddress {
                    name: "Demo".into(),
                    address: "user@example.com".into(),
                }],
                cc: vec![],
                date_unix: 200,
                snippet: "Please review Q4 invoice".into(),
                body_text: "Hello, please review the attached Q4 invoice PDF.".into(),
                body_html: None,
                is_read: false,
                is_starred: true,
                has_attachments: true,
                raw_size: 2048,
                body_loaded: true,
                calendar: None,
                attachments: vec![],
            })
            .unwrap();
        store
            .upsert_message(&MessageDetail {
                id: "msg-2".into(),
                account_id: "acc-1".into(),
                folder_id: "fld-inbox".into(),
                uid: 2,
                message_id_header: "<2@example.com>".into(),
                thread_id: "t-2".into(),
                subject: "Rust release notes".into(),
                from_name: "Bob Dev".into(),
                from_addr: "bob@rust.dev".into(),
                to: vec![],
                cc: vec![],
                date_unix: 300,
                snippet: "New async improvements".into(),
                body_text: "Highlights from the latest Rust release.".into(),
                body_html: None,
                is_read: true,
                is_starred: false,
                has_attachments: false,
                raw_size: 1024,
                body_loaded: true,
                calendar: None,
                attachments: vec![],
            })
            .unwrap();
        store
    }

    #[test]
    fn upsert_is_idempotent_and_counts_unread() {
        let store = seed_store();
        let folders = store.list_folders("acc-1").unwrap();
        assert_eq!(folders[0].total_count, 2);
        assert_eq!(folders[0].unread_count, 1);

        // Upsert same (folder_id, uid) updates row without duplicating.
        let mut updated = store.get_message("msg-1").unwrap().unwrap();
        updated.subject = "Quarterly invoice update (revised)".into();
        updated.is_read = true;
        store.upsert_message(&updated).unwrap();

        let folders = store.list_folders("acc-1").unwrap();
        assert_eq!(folders[0].total_count, 2);
        assert_eq!(folders[0].unread_count, 0);
    }

    #[test]
    fn fts5_search_matches_subject_sender_and_body_with_filters() {
        let store = seed_store();

        let by_subject = store
            .search_messages(&SearchQuery {
                text: "invoice".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(by_subject.len(), 1);
        assert_eq!(by_subject[0].id, "msg-1");

        let by_sender = store
            .search_messages(&SearchQuery {
                text: "bob@rust".into(),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(by_sender.len(), 1);
        assert_eq!(by_sender[0].id, "msg-2");

        let unread_starred = store
            .search_messages(&SearchQuery {
                unread_only: true,
                starred_only: true,
                has_attachments: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(unread_starred.len(), 1);
        assert_eq!(unread_starred[0].id, "msg-1");
    }
}
