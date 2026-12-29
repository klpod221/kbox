// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use async_imap::extensions::idle::IdleResponse;

use crate::error::{KBoxError, Result};
use crate::imap::client::connect_imap;
use crate::models::{Account, AccountSecret};

/// Connects to `INBOX` and waits for push activity using RFC 2177 IMAP IDLE.
/// Returns `Ok(true)` when new server data arrives, `Ok(false)` on normal timeout.
pub async fn wait_for_inbox_activity(
    account: &Account,
    secret: &AccountSecret,
    idle_timeout: Duration,
) -> Result<bool> {
    let mut session = connect_imap(account, secret).await?;
    session
        .select("INBOX")
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP SELECT INBOX failed: {e}")))?;

    let mut idle = session.idle();
    idle.init()
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP IDLE init failed: {e}")))?;

    let (wait_future, _stop_source) = idle.wait_with_timeout(idle_timeout);
    let outcome = wait_future
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP IDLE wait failed: {e}")))?;

    let mut session = idle
        .done()
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP IDLE done failed: {e}")))?;
    let _ = session.logout().await;

    Ok(matches!(outcome, IdleResponse::NewData(_)))
}
