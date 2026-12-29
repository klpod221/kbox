// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::params;

use crate::error::Result;
use crate::models::Contact;
use crate::storage::MailStore;

impl MailStore {
    /// Inserts or updates a contact for recipient autocomplete.
    /// Keeps an existing non-empty display name when the incoming name is empty.
    pub fn upsert_contact(
        &self,
        email: &str,
        name: &str,
        boost: i64,
        now_unix: i64,
    ) -> Result<()> {
        let normalized = email.trim().to_ascii_lowercase();
        if normalized.is_empty() || !normalized.contains('@') {
            return Ok(());
        }
        let clean_name = name.trim();
        let weight = boost.max(1);
        self.conn().execute(
            "INSERT INTO contacts (email, name, use_count, last_used_unix)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(email) DO UPDATE SET
                 name = CASE
                     WHEN excluded.name != '' THEN excluded.name
                     ELSE contacts.name
                 END,
                 use_count = contacts.use_count + excluded.use_count,
                 last_used_unix = MAX(contacts.last_used_unix, excluded.last_used_unix)",
            params![normalized, clean_name, weight, now_unix],
        )?;
        Ok(())
    }

    pub fn search_contacts(&self, query: &str, limit: u32) -> Result<Vec<Contact>> {
        let pattern = format!("%{}%", query.trim().to_ascii_lowercase());
        let cap = limit.clamp(1, 50);
        let mut stmt = self.conn().prepare(
            "SELECT email, name, use_count, last_used_unix
             FROM contacts
             WHERE LOWER(email) LIKE ?1 OR LOWER(name) LIKE ?1
             ORDER BY use_count DESC, last_used_unix DESC, email ASC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![pattern, cap], |row| {
            Ok(Contact {
                email: row.get(0)?,
                name: row.get(1)?,
                use_count: row.get(2)?,
                last_used_unix: row.get(3)?,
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

    #[test]
    fn contacts_upsert_preserves_name_and_ranks_by_use_count() {
        let store = MailStore::open_in_memory().unwrap();
        store
            .upsert_contact("Alice@Example.com", "Alice Nguyen", 1, 100)
            .unwrap();
        store.upsert_contact("alice@example.com", "", 2, 200).unwrap();
        store
            .upsert_contact("bob@example.com", "Bob Tran", 1, 300)
            .unwrap();
        store.upsert_contact("not-an-email", "Bad", 5, 400).unwrap();

        let all = store.search_contacts("", 10).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].email, "alice@example.com");
        assert_eq!(all[0].name, "Alice Nguyen");
        assert_eq!(all[0].use_count, 3);
        assert_eq!(all[0].last_used_unix, 200);

        let filtered = store.search_contacts("tran", 10).unwrap();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].email, "bob@example.com");
    }
}
