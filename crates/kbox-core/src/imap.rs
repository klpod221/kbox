// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod client;
pub mod idle;
pub mod parser;
pub mod sync;

pub use client::{connect_imap, ensure_rustls_provider, test_imap_connection};
pub use idle::wait_for_inbox_activity;
pub use parser::{detect_folder_role, parse_header_only_message, parse_raw_message};
pub use sync::{
    NewMessageNotice, SyncProgress, SyncReport, append_to_sent,
    backfill_folder_headers_with_progress, fetch_attachment_bytes, fetch_message_body,
    format_imap_since_date, imap_delete_messages, imap_move_messages, imap_set_flags,
    sync_account_with_progress, sync_folder_with_progress, sync_inbox_new_messages,
};
