// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthKind {
    ImapPassword,
    OAuth2Gmail,
    OAuth2Outlook,
}

impl AuthKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::ImapPassword => "imap_password",
            Self::OAuth2Gmail => "oauth2_gmail",
            Self::OAuth2Outlook => "oauth2_outlook",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "oauth2_gmail" => Self::OAuth2Gmail,
            "oauth2_outlook" => Self::OAuth2Outlook,
            _ => Self::ImapPassword,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccountProvider {
    Gmail,
    Outlook,
    ICloud,
    Fastmail,
    Zoho,
    ProtonBridge,
    Custom,
}

impl AccountProvider {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Gmail => "gmail",
            Self::Outlook => "outlook",
            Self::ICloud => "icloud",
            Self::Fastmail => "fastmail",
            Self::Zoho => "zoho",
            Self::ProtonBridge => "proton_bridge",
            Self::Custom => "custom",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "gmail" => Self::Gmail,
            "outlook" => Self::Outlook,
            "icloud" => Self::ICloud,
            "fastmail" => Self::Fastmail,
            "zoho" => Self::Zoho,
            "proton_bridge" => Self::ProtonBridge,
            _ => Self::Custom,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub provider: AccountProvider,
    pub auth_kind: AuthKind,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_tls: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls: bool,
    pub signature: String,
    #[serde(default)]
    pub oauth_app_id: Option<String>,
    #[serde(default)]
    pub password_id: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    pub created_at_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AccountSecret {
    Password {
        imap_password: String,
        smtp_password: String,
    },
    OAuth2 {
        access_token: String,
        refresh_token: String,
        expires_at_unix: i64,
    },
}
