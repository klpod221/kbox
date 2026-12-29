// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

use crate::models::{AccountProvider, AuthKind};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderPreset {
    pub provider: AccountProvider,
    pub label: String,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_tls: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls: bool,
    pub supports_oauth2: bool,
    pub default_auth_kind: AuthKind,
}

pub fn all_provider_presets() -> Vec<ProviderPreset> {
    vec![
        ProviderPreset {
            provider: AccountProvider::Gmail,
            label: "Gmail".into(),
            imap_host: "imap.gmail.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.gmail.com".into(),
            smtp_port: 465,
            smtp_tls: true,
            supports_oauth2: true,
            default_auth_kind: AuthKind::OAuth2Gmail,
        },
        ProviderPreset {
            provider: AccountProvider::Outlook,
            label: "Outlook / Microsoft 365".into(),
            imap_host: "outlook.office365.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.office365.com".into(),
            smtp_port: 587,
            smtp_tls: false,
            supports_oauth2: true,
            default_auth_kind: AuthKind::OAuth2Outlook,
        },
        ProviderPreset {
            provider: AccountProvider::ICloud,
            label: "iCloud Mail".into(),
            imap_host: "imap.mail.me.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.mail.me.com".into(),
            smtp_port: 587,
            smtp_tls: false,
            supports_oauth2: false,
            default_auth_kind: AuthKind::ImapPassword,
        },
        ProviderPreset {
            provider: AccountProvider::Fastmail,
            label: "Fastmail".into(),
            imap_host: "imap.fastmail.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.fastmail.com".into(),
            smtp_port: 465,
            smtp_tls: true,
            supports_oauth2: false,
            default_auth_kind: AuthKind::ImapPassword,
        },
        ProviderPreset {
            provider: AccountProvider::Zoho,
            label: "Zoho Mail".into(),
            imap_host: "imap.zoho.com".into(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: "smtp.zoho.com".into(),
            smtp_port: 465,
            smtp_tls: true,
            supports_oauth2: false,
            default_auth_kind: AuthKind::ImapPassword,
        },
        ProviderPreset {
            provider: AccountProvider::ProtonBridge,
            label: "Proton Mail Bridge".into(),
            imap_host: "127.0.0.1".into(),
            imap_port: 1143,
            imap_tls: false,
            smtp_host: "127.0.0.1".into(),
            smtp_port: 1025,
            smtp_tls: false,
            supports_oauth2: false,
            default_auth_kind: AuthKind::ImapPassword,
        },
        ProviderPreset {
            provider: AccountProvider::Custom,
            label: "Custom IMAP / SMTP".into(),
            imap_host: String::new(),
            imap_port: 993,
            imap_tls: true,
            smtp_host: String::new(),
            smtp_port: 465,
            smtp_tls: true,
            supports_oauth2: false,
            default_auth_kind: AuthKind::ImapPassword,
        },
    ]
}
