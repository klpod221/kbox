// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod client;
pub mod parser;
pub mod sync;

pub use client::{connect_imap, ensure_rustls_provider, test_imap_connection};
pub use parser::{detect_folder_role, parse_raw_message};
pub use sync::{
    SyncProgress, SyncReport, append_to_sent, sync_account_with_progress,
    sync_folder_with_progress,
};
