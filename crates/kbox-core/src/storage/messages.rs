// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use rusqlite::{OptionalExtension, params};

use crate::error::{KBoxError, Result};
use crate::models::{AttachmentMeta, EmailAddress, MessageDetail, MessageSummary};
use crate::storage::MailStore;

impl MailStore {
    /// Inserts or updates a message idempotently by `(folder_id, uid)` and refreshes folder counts.
    pub fn upsert_message(&self, msg: &MessageDetail) -> Result<()> {
        let to_json = serde_json::to_string(&msg.to)?;
        let cc_json = serde_json::to_string(&msg.cc)?;
        let calendar_json = msg
            .calendar
            .as_ref()
            .and_then(|c| serde_json::to_string(c).ok());
        self.conn().execute(
            "INSERT INTO messages (
                id, account_id, folder_id, uid, message_id_header, thread_id,
                subject, from_name, from_addr, to_json, cc_json, date_unix,
                snippet, body_text, body_html, is_read, is_starred, has_attachments,
                raw_size, body_loaded, calendar_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)
            ON CONFLICT(folder_id, uid) DO UPDATE SET
                message_id_header = excluded.message_id_header,
                thread_id = excluded.thread_id,
                subject = excluded.subject,
                from_name = excluded.from_name,
                from_addr = excluded.from_addr,
                to_json = excluded.to_json,
                cc_json = excluded.cc_json,
                date_unix = excluded.date_unix,
                snippet = excluded.snippet,
                body_text = excluded.body_text,
                body_html = excluded.body_html,
                is_read = excluded.is_read,
                is_starred = excluded.is_starred,
                has_attachments = excluded.has_attachments,
                raw_size = excluded.raw_size,
                body_loaded = excluded.body_loaded,
                calendar_json = excluded.calendar_json",
            params![
                msg.id,
                msg.account_id,
                msg.folder_id,
                msg.uid,
                msg.message_id_header,
                msg.thread_id,
                msg.subject,
                msg.from_name,
                msg.from_addr,
                to_json,
                cc_json,
                msg.date_unix,
                msg.snippet,
                msg.body_text,
                msg.body_html,
                msg.is_read as i32,
                msg.is_starred as i32,
                msg.has_attachments as i32,
                msg.raw_size as i64,
                msg.body_loaded as i32,
                calendar_json,
            ],
        )?;
        self.refresh_folder_counts(&msg.folder_id)?;
        Ok(())
    }

    /// Inserts a lightweight header-only message row without overwriting an already-hydrated message.
    pub fn upsert_message_header(&self, msg: &MessageDetail) -> Result<()> {
        let to_json = serde_json::to_string(&msg.to)?;
        let cc_json = serde_json::to_string(&msg.cc)?;
        self.conn().execute(
            "INSERT INTO messages (
                id, account_id, folder_id, uid, message_id_header, thread_id,
                subject, from_name, from_addr, to_json, cc_json, date_unix,
                snippet, body_text, body_html, is_read, is_starred, has_attachments, raw_size, body_loaded
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, 0)
            ON CONFLICT(folder_id, uid) DO NOTHING",
            params![
                msg.id,
                msg.account_id,
                msg.folder_id,
                msg.uid,
                msg.message_id_header,
                msg.thread_id,
                msg.subject,
                msg.from_name,
                msg.from_addr,
                to_json,
                cc_json,
                msg.date_unix,
                msg.snippet,
                msg.body_text,
                msg.body_html,
                msg.is_read as i32,
                msg.is_starred as i32,
                msg.has_attachments as i32,
                msg.raw_size as i64,
            ],
        )?;
        self.refresh_folder_counts(&msg.folder_id)?;
        Ok(())
    }

    pub fn list_messages(
        &self,
        folder_id: &str,
        limit: u32,
        offset: u32,
    ) -> Result<Vec<MessageSummary>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, account_id, folder_id, uid, message_id_header, thread_id,
                    subject, from_name, from_addr, date_unix, snippet,
                    is_read, is_starred, has_attachments
             FROM messages
             WHERE folder_id = ?1
             ORDER BY date_unix DESC, uid DESC
             LIMIT ?2 OFFSET ?3",
        )?;
        let rows = stmt.query_map(params![folder_id, limit, offset], |row| {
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
        let mut list = Vec::new();
        for row in rows {
            list.push(row?);
        }
        Ok(list)
    }

    pub fn get_message(&self, message_id: &str) -> Result<Option<MessageDetail>> {
        let row = self
            .conn()
            .query_row(
                "SELECT id, account_id, folder_id, uid, message_id_header, thread_id,
                        subject, from_name, from_addr, to_json, cc_json, date_unix,
                        snippet, body_text, body_html, is_read, is_starred, has_attachments,
                        raw_size, body_loaded, calendar_json
                 FROM messages
                 WHERE id = ?1",
                params![message_id],
                |row| {
                    let to_json: String = row.get(9)?;
                    let cc_json: String = row.get(10)?;
                    let to: Vec<EmailAddress> =
                        serde_json::from_str(&to_json).unwrap_or_default();
                    let cc: Vec<EmailAddress> =
                        serde_json::from_str(&cc_json).unwrap_or_default();
                    let calendar_json: Option<String> = row.get(20)?;
                    let calendar = calendar_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok());
                    Ok(MessageDetail {
                        id: row.get(0)?,
                        account_id: row.get(1)?,
                        folder_id: row.get(2)?,
                        uid: row.get(3)?,
                        message_id_header: row.get(4)?,
                        thread_id: row.get(5)?,
                        subject: row.get(6)?,
                        from_name: row.get(7)?,
                        from_addr: row.get(8)?,
                        to,
                        cc,
                        date_unix: row.get(11)?,
                        snippet: row.get(12)?,
                        body_text: row.get(13)?,
                        body_html: row.get(14)?,
                        is_read: row.get::<_, i32>(15)? != 0,
                        is_starred: row.get::<_, i32>(16)? != 0,
                        has_attachments: row.get::<_, i32>(17)? != 0,
                        raw_size: row.get::<_, i64>(18)? as u64,
                        body_loaded: row.get::<_, i32>(19)? != 0,
                        calendar,
                        attachments: Vec::new(),
                    })
                },
            )
            .optional()?;

        let Some(mut msg) = row else {
            return Ok(None);
        };
        msg.attachments = self.list_attachments(&msg.id)?;
        Ok(Some(msg))
    }

    pub fn list_thread_messages(
        &self,
        account_id: &str,
        thread_id: &str,
    ) -> Result<Vec<MessageDetail>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, account_id, folder_id, uid, message_id_header, thread_id,
                    subject, from_name, from_addr, to_json, cc_json, date_unix,
                    snippet, body_text, body_html, is_read, is_starred, has_attachments,
                    raw_size, body_loaded, calendar_json
             FROM messages
             WHERE account_id = ?1 AND thread_id = ?2
             ORDER BY date_unix ASC, uid ASC",
        )?;
        let rows = stmt.query_map(params![account_id, thread_id], |row| {
            let to_json: String = row.get(9)?;
            let cc_json: String = row.get(10)?;
            let to: Vec<EmailAddress> = serde_json::from_str(&to_json).unwrap_or_default();
            let cc: Vec<EmailAddress> = serde_json::from_str(&cc_json).unwrap_or_default();
            let calendar_json: Option<String> = row.get(20)?;
            let calendar = calendar_json
                .as_deref()
                .and_then(|s| serde_json::from_str(s).ok());
            Ok(MessageDetail {
                id: row.get(0)?,
                account_id: row.get(1)?,
                folder_id: row.get(2)?,
                uid: row.get(3)?,
                message_id_header: row.get(4)?,
                thread_id: row.get(5)?,
                subject: row.get(6)?,
                from_name: row.get(7)?,
                from_addr: row.get(8)?,
                to,
                cc,
                date_unix: row.get(11)?,
                snippet: row.get(12)?,
                body_text: row.get(13)?,
                body_html: row.get(14)?,
                is_read: row.get::<_, i32>(15)? != 0,
                is_starred: row.get::<_, i32>(16)? != 0,
                has_attachments: row.get::<_, i32>(17)? != 0,
                raw_size: row.get::<_, i64>(18)? as u64,
                body_loaded: row.get::<_, i32>(19)? != 0,
                calendar,
                attachments: Vec::new(),
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn list_attachments(&self, message_id: &str) -> Result<Vec<AttachmentMeta>> {
        let mut stmt = self.conn().prepare(
            "SELECT id, message_id, filename, content_type, size_bytes, content_id
             FROM attachments
             WHERE message_id = ?1
             ORDER BY filename ASC",
        )?;
        let rows = stmt.query_map(params![message_id], |row| {
            Ok(AttachmentMeta {
                id: row.get(0)?,
                message_id: row.get(1)?,
                filename: row.get(2)?,
                content_type: row.get(3)?,
                size_bytes: row.get::<_, i64>(4)? as u64,
                content_id: row.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn set_message_flags(
        &self,
        message_ids: &[String],
        is_read: Option<bool>,
        is_starred: Option<bool>,
    ) -> Result<()> {
        if message_ids.is_empty() {
            return Ok(());
        }
        let mut affected_folders = Vec::new();
        for id in message_ids {
            let folder_id: Option<String> = self
                .conn()
                .query_row(
                    "SELECT folder_id FROM messages WHERE id = ?1",
                    params![id],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(folder_id) = folder_id else {
                return Err(KBoxError::NotFound(format!("message {id}")));
            };
            if let Some(read) = is_read {
                self.conn().execute(
                    "UPDATE messages SET is_read = ?1 WHERE id = ?2",
                    params![read as i32, id],
                )?;
            }
            if let Some(starred) = is_starred {
                self.conn().execute(
                    "UPDATE messages SET is_starred = ?1 WHERE id = ?2",
                    params![starred as i32, id],
                )?;
            }
            if !affected_folders.contains(&folder_id) {
                affected_folders.push(folder_id);
            }
        }
        for folder_id in affected_folders {
            self.refresh_folder_counts(&folder_id)?;
        }
        Ok(())
    }

    pub fn max_uid_in_folder(&self, folder_id: &str) -> Result<u32> {
        let max_uid: Option<u32> = self.conn().query_row(
            "SELECT MAX(uid) FROM messages WHERE folder_id = ?1",
            params![folder_id],
            |row| row.get(0),
        )?;
        Ok(max_uid.unwrap_or(0))
    }

    pub fn get_message_imap_location(
        &self,
        message_id: &str,
    ) -> Result<Option<(String, String, String, u32)>> {
        let row: Option<(String, String, String, u32)> = self
            .conn()
            .query_row(
                "SELECT m.account_id, m.folder_id, f.remote_name, m.uid
                 FROM messages m
                 JOIN folders f ON f.id = m.folder_id
                 WHERE m.id = ?1",
                params![message_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?;
        Ok(row)
    }

    pub fn min_uid_in_folder(&self, folder_id: &str) -> Result<Option<u32>> {
        let min_uid: Option<u32> = self.conn().query_row(
            "SELECT MIN(uid) FROM messages WHERE folder_id = ?1",
            params![folder_id],
            |row| row.get(0),
        )?;
        Ok(min_uid)
    }

    pub fn has_message(&self, folder_id: &str, uid: u32) -> Result<bool> {
        let exists: Option<i32> = self
            .conn()
            .query_row(
                "SELECT 1 FROM messages WHERE folder_id = ?1 AND uid = ?2",
                params![folder_id, uid],
                |row| row.get(0),
            )
            .optional()?;
        Ok(exists.is_some())
    }

    /// Returns `(account_id, remote_folder_name, uid)` for syncing flag/delete/move actions back to IMAP.
    pub fn get_messages_imap_targets(
        &self,
        message_ids: &[String],
    ) -> Result<Vec<(String, String, u32)>> {
        let mut out = Vec::new();
        for id in message_ids {
            let row: Option<(String, String, u32)> = self
                .conn()
                .query_row(
                    "SELECT m.account_id, f.remote_name, m.uid
                     FROM messages m
                     JOIN folders f ON f.id = m.folder_id
                     WHERE m.id = ?1",
                    params![id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            if let Some(target) = row {
                out.push(target);
            }
        }
        Ok(out)
    }

    pub fn save_attachments(&self, attachments: &[AttachmentMeta]) -> Result<()> {
        for att in attachments {
            self.conn().execute(
                "INSERT INTO attachments (id, message_id, filename, content_type, size_bytes, content_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                     filename = excluded.filename,
                     content_type = excluded.content_type,
                     size_bytes = excluded.size_bytes,
                     content_id = excluded.content_id",
                params![
                    att.id,
                    att.message_id,
                    att.filename,
                    att.content_type,
                    att.size_bytes as i64,
                    att.content_id,
                ],
            )?;
        }
        Ok(())
    }

    pub fn delete_messages(&self, message_ids: &[String]) -> Result<()> {
        if message_ids.is_empty() {
            return Ok(());
        }
        let mut affected_folders = Vec::new();
        for id in message_ids {
            let folder_id: Option<String> = self
                .conn()
                .query_row(
                    "SELECT folder_id FROM messages WHERE id = ?1",
                    params![id],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(fid) = folder_id {
                self.conn()
                    .execute("DELETE FROM messages WHERE id = ?1", params![id])?;
                if !affected_folders.contains(&fid) {
                    affected_folders.push(fid);
                }
            }
        }
        for folder_id in affected_folders {
            self.refresh_folder_counts(&folder_id)?;
        }
        Ok(())
    }

    pub fn move_messages(&self, message_ids: &[String], target_folder_id: &str) -> Result<()> {
        if message_ids.is_empty() {
            return Ok(());
        }
        let mut affected_folders = vec![target_folder_id.to_string()];
        for id in message_ids {
            let source_folder: Option<String> = self
                .conn()
                .query_row(
                    "SELECT folder_id FROM messages WHERE id = ?1",
                    params![id],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(src) = source_folder {
                self.conn().execute(
                    "UPDATE messages SET folder_id = ?1 WHERE id = ?2",
                    params![target_folder_id, id],
                )?;
                if !affected_folders.contains(&src) {
                    affected_folders.push(src);
                }
            }
        }
        for folder_id in affected_folders {
            self.refresh_folder_counts(&folder_id)?;
        }
        Ok(())
    }

    /// Marks every unread message in a folder as read and returns their IMAP targets.
    pub fn mark_folder_all_read(&self, folder_id: &str) -> Result<Vec<(String, String, u32)>> {
        let mut stmt = self.conn().prepare(
            "SELECT m.account_id, f.remote_name, m.uid
             FROM messages m
             JOIN folders f ON f.id = m.folder_id
             WHERE m.folder_id = ?1 AND m.is_read = 0",
        )?;
        let rows = stmt.query_map(params![folder_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        let mut targets = Vec::new();
        for row in rows {
            targets.push(row?);
        }
        self.conn().execute(
            "UPDATE messages SET is_read = 1 WHERE folder_id = ?1 AND is_read = 0",
            params![folder_id],
        )?;
        self.refresh_folder_counts(folder_id)?;
        Ok(targets)
    }

    /// Deletes all messages in a folder from SQLite and returns their IMAP targets.
    pub fn empty_folder(&self, folder_id: &str) -> Result<Vec<(String, String, u32)>> {
        let mut stmt = self.conn().prepare(
            "SELECT m.account_id, f.remote_name, m.uid
             FROM messages m
             JOIN folders f ON f.id = m.folder_id
             WHERE m.folder_id = ?1",
        )?;
        let rows = stmt.query_map(params![folder_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        let mut targets = Vec::new();
        for row in rows {
            targets.push(row?);
        }
        self.conn().execute(
            "DELETE FROM messages WHERE folder_id = ?1",
            params![folder_id],
        )?;
        self.refresh_folder_counts(folder_id)?;
        Ok(targets)
    }
}
