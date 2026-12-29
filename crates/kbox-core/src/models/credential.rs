// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::models::AccountProvider;
use crate::oauth::OAuthProvider;
use crate::vault::VaultBackend;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OAuthAppMeta {
    pub id: String,
    pub name: String,
    pub provider: OAuthProvider,
    pub client_id: String,
    pub has_secret: bool,
    pub usage_count: u32,
    pub created_at_unix: i64,
    pub updated_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedPasswordMeta {
    pub id: String,
    pub name: String,
    pub username_hint: String,
    pub provider: AccountProvider,
    pub usage_count: u32,
    pub created_at_unix: i64,
    pub updated_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultStatus {
    pub backend: VaultBackend,
    pub oauth_app_count: usize,
    pub saved_password_count: usize,
    pub account_secret_count: usize,
}
