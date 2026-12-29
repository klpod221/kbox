// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmailTemplate {
    pub id: String,
    pub name: String,
    pub subject: String,
    pub body_html: String,
    pub body_text: String,
    pub updated_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailRule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    /// `from` | `subject` | `any`
    pub match_field: String,
    pub match_value: String,
    /// `mark_read` | `star` | `move_archive` | `move_trash`
    pub action_kind: String,
    pub created_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduledEmail {
    pub id: String,
    pub account_id: String,
    pub email_json: String,
    pub send_at_unix: i64,
    pub created_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnoozedMessage {
    pub message_id: String,
    pub account_id: String,
    pub wake_at_unix: i64,
}
