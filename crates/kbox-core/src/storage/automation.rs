// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::params;

use crate::error::Result;
use crate::models::{EmailTemplate, FolderRole, MailRule, MessageDetail, ScheduledEmail, SnoozedMessage};
use crate::storage::MailStore;

impl MailStore {
    pub fn list_templates(&self) -> Result<Vec<EmailTemplate>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, name, subject, body_html, body_text, updated_at_unix
             FROM email_templates
             ORDER BY updated_at_unix DESC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(EmailTemplate {
                id: row.get(0)?,
                name: row.get(1)?,
                subject: row.get(2)?,
                body_html: row.get(3)?,
                body_text: row.get(4)?,
                updated_at_unix: row.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn upsert_template(&self, tpl: &EmailTemplate) -> Result<()> {
        self.conn().execute(
            "INSERT INTO email_templates (id, name, subject, body_html, body_text, updated_at_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 subject = excluded.subject,
                 body_html = excluded.body_html,
                 body_text = excluded.body_text,
                 updated_at_unix = excluded.updated_at_unix",
            params![
                tpl.id,
                tpl.name,
                tpl.subject,
                tpl.body_html,
                tpl.body_text,
                tpl.updated_at_unix,
            ],
        )?;
        Ok(())
    }

    pub fn delete_template(&self, id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM email_templates WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_rules(&self) -> Result<Vec<MailRule>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, name, enabled, match_field, match_value, action_kind, created_at_unix
             FROM mail_rules
             ORDER BY created_at_unix ASC, name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(MailRule {
                id: row.get(0)?,
                name: row.get(1)?,
                enabled: row.get::<_, i32>(2)? != 0,
                match_field: row.get(3)?,
                match_value: row.get(4)?,
                action_kind: row.get(5)?,
                created_at_unix: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn upsert_rule(&self, rule: &MailRule) -> Result<()> {
        self.conn().execute(
            "INSERT INTO mail_rules (id, name, enabled, match_field, match_value, action_kind, created_at_unix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                 name = excluded.name,
                 enabled = excluded.enabled,
                 match_field = excluded.match_field,
                 match_value = excluded.match_value,
                 action_kind = excluded.action_kind",
            params![
                rule.id,
                rule.name,
                rule.enabled as i32,
                rule.match_field,
                rule.match_value,
                rule.action_kind,
                rule.created_at_unix,
            ],
        )?;
        Ok(())
    }

    pub fn delete_rule(&self, id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM mail_rules WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Evaluates enabled mail rules against a newly arrived message.
    /// Returns an optional target folder ID if a move rule matched.
    pub fn apply_rules_to_message(&self, msg: &mut MessageDetail) -> Result<Option<String>> {
        let rules = self.list_rules()?;
        let from_lower = format!("{} {}", msg.from_name, msg.from_addr).to_ascii_lowercase();
        let subj_lower = msg.subject.to_ascii_lowercase();
        let mut move_target: Option<String> = None;

        for rule in rules {
            if !rule.enabled {
                continue;
            }
            let needle = rule.match_value.trim().to_ascii_lowercase();
            if needle.is_empty() {
                continue;
            }
            let matched = match rule.match_field.as_str() {
                "from" => from_lower.contains(&needle),
                "subject" => subj_lower.contains(&needle),
                _ => from_lower.contains(&needle) || subj_lower.contains(&needle),
            };
            if !matched {
                continue;
            }
            match rule.action_kind.as_str() {
                "mark_read" => msg.is_read = true,
                "star" => msg.is_starred = true,
                "move_archive" => {
                    if let Ok(folders) = self.list_folders(&msg.account_id)
                        && let Some(f) = folders.into_iter().find(|f| f.role == FolderRole::Archive)
                    {
                        move_target = Some(f.id);
                    }
                }
                "move_trash" => {
                    if let Ok(folders) = self.list_folders(&msg.account_id)
                        && let Some(f) = folders.into_iter().find(|f| f.role == FolderRole::Trash)
                    {
                        move_target = Some(f.id);
                    }
                }
                _ => {}
            }
        }
        Ok(move_target)
    }

    pub fn schedule_email(&self, item: &ScheduledEmail) -> Result<()> {
        self.conn().execute(
            "INSERT INTO scheduled_emails (id, account_id, email_json, send_at_unix, created_at_unix)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                item.id,
                item.account_id,
                item.email_json,
                item.send_at_unix,
                item.created_at_unix,
            ],
        )?;
        Ok(())
    }

    pub fn list_scheduled_emails(&self) -> Result<Vec<ScheduledEmail>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, account_id, email_json, send_at_unix, created_at_unix
             FROM scheduled_emails
             ORDER BY send_at_unix ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ScheduledEmail {
                id: row.get(0)?,
                account_id: row.get(1)?,
                email_json: row.get(2)?,
                send_at_unix: row.get(3)?,
                created_at_unix: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn take_due_scheduled_emails(&self, now_unix: i64) -> Result<Vec<ScheduledEmail>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, account_id, email_json, send_at_unix, created_at_unix
             FROM scheduled_emails
             WHERE send_at_unix <= ?1
             ORDER BY send_at_unix ASC",
        )?;
        let rows = stmt.query_map(params![now_unix], |row| {
            Ok(ScheduledEmail {
                id: row.get(0)?,
                account_id: row.get(1)?,
                email_json: row.get(2)?,
                send_at_unix: row.get(3)?,
                created_at_unix: row.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        self.conn().execute(
            "DELETE FROM scheduled_emails WHERE send_at_unix <= ?1",
            params![now_unix],
        )?;
        Ok(out)
    }

    pub fn delete_scheduled_email(&self, id: &str) -> Result<()> {
        self.conn()
            .execute("DELETE FROM scheduled_emails WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn snooze_message(&self, item: &SnoozedMessage) -> Result<()> {
        self.conn().execute(
            "INSERT INTO snoozed_messages (message_id, account_id, wake_at_unix)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(message_id) DO UPDATE SET wake_at_unix = excluded.wake_at_unix",
            params![item.message_id, item.account_id, item.wake_at_unix],
        )?;
        Ok(())
    }

    pub fn take_due_snoozed_messages(&self, now_unix: i64) -> Result<Vec<SnoozedMessage>> {
        let mut stmt = self.conn().prepare(
            "SELECT message_id, account_id, wake_at_unix
             FROM snoozed_messages
             WHERE wake_at_unix <= ?1",
        )?;
        let rows = stmt.query_map(params![now_unix], |row| {
            Ok(SnoozedMessage {
                message_id: row.get(0)?,
                account_id: row.get(1)?,
                wake_at_unix: row.get(2)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        self.conn().execute(
            "DELETE FROM snoozed_messages WHERE wake_at_unix <= ?1",
            params![now_unix],
        )?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_crud_and_rules_apply() {
        let store = MailStore::open_in_memory().unwrap();
        let tpl = EmailTemplate {
            id: "tpl-1".into(),
            name: "Thanks".into(),
            subject: "Thank you".into(),
            body_html: "<p>Thanks!</p>".into(),
            body_text: "Thanks!".into(),
            updated_at_unix: 100,
        };
        store.upsert_template(&tpl).unwrap();
        assert_eq!(store.list_templates().unwrap().len(), 1);
        store.delete_template("tpl-1").unwrap();
        assert!(store.list_templates().unwrap().is_empty());

        store
            .upsert_rule(&MailRule {
                id: "r-1".into(),
                name: "Auto star receipts".into(),
                enabled: true,
                match_field: "subject".into(),
                match_value: "receipt".into(),
                action_kind: "star".into(),
                created_at_unix: 100,
            })
            .unwrap();
        let mut msg = MessageDetail {
            id: "m1".into(),
            account_id: "a1".into(),
            folder_id: "f1".into(),
            uid: 1,
            message_id_header: String::new(),
            thread_id: "t1".into(),
            subject: "Your Receipt #42".into(),
            from_name: "Shop".into(),
            from_addr: "billing@shop.test".into(),
            to: vec![],
            cc: vec![],
            date_unix: 100,
            snippet: String::new(),
            body_text: String::new(),
            body_html: None,
            is_read: false,
            is_starred: false,
            has_attachments: false,
            raw_size: 0,
            body_loaded: true,
            calendar: None,
            attachments: vec![],
        };
        let target = store.apply_rules_to_message(&mut msg).unwrap();
        assert!(target.is_none());
        assert!(msg.is_starred);
    }
}
