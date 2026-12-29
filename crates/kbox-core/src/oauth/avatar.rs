// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::models::{Account, AccountSecret, AuthKind};
use crate::oauth::providers::{OAuthProvider, refresh_access_token_with_scope};

const MAX_AVATAR_BYTES: usize = 512 * 1024;
const GOOGLE_USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v2/userinfo";
const OUTLOOK_PHOTO_URL: &str = "https://graph.microsoft.com/v1.0/me/photo/$value";

#[derive(Debug, Deserialize)]
struct GoogleUserInfo {
    #[serde(default)]
    picture: Option<String>,
}

fn gravatar_url_for_email(email: &str) -> String {
    let normalized = email.trim().to_lowercase();
    let digest = Sha256::digest(normalized.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    format!("https://www.gravatar.com/avatar/{hex}?s=96&d=404")
}

async fn download_image_as_data_uri(
    client: &reqwest::Client,
    url: &str,
    bearer: Option<&str>,
) -> Option<String> {
    let mut req = client.get(url);
    if let Some(token) = bearer {
        req = req.bearer_auth(token);
    }
    let resp = req.send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let mime = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| ct.split(';').next().unwrap_or("").trim().to_ascii_lowercase())
        .filter(|ct| ct.starts_with("image/"))?;
    let bytes = resp.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > MAX_AVATAR_BYTES {
        return None;
    }
    let encoded = STANDARD.encode(&bytes);
    Some(format!("data:{mime};base64,{encoded}"))
}

async fn fetch_gravatar(client: &reqwest::Client, email: &str) -> Option<String> {
    let url = gravatar_url_for_email(email);
    download_image_as_data_uri(client, &url, None).await
}

/// Fetches an account avatar as a cached `data:image/...;base64,...` URI.
/// Tries Google UserInfo / Microsoft Graph photo first, then falls back to Gravatar.
pub async fn fetch_account_avatar(
    account: &Account,
    secret: &AccountSecret,
    oauth_client: Option<(&str, Option<&str>)>,
) -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .ok()?;

    let provider_avatar = match (account.auth_kind, secret) {
        (AuthKind::OAuth2Gmail, AccountSecret::OAuth2 { access_token, .. }) => {
            let info = client
                .get(GOOGLE_USERINFO_URL)
                .bearer_auth(access_token)
                .send()
                .await
                .ok()?;
            if info.status().is_success() {
                let parsed: GoogleUserInfo = info.json().await.ok()?;
                if let Some(url) = parsed.picture.as_deref().filter(|s| !s.trim().is_empty()) {
                    download_image_as_data_uri(&client, url, None).await
                } else {
                    None
                }
            } else {
                None
            }
        }
        (
            AuthKind::OAuth2Outlook,
            AccountSecret::OAuth2 {
                access_token,
                refresh_token,
                ..
            },
        ) => {
            let direct = download_image_as_data_uri(&client, OUTLOOK_PHOTO_URL, Some(access_token))
                .await;
            if direct.is_some() {
                direct
            } else if let Some((cid, csec)) = oauth_client
                && !refresh_token.trim().is_empty()
            {
                match refresh_access_token_with_scope(
                    OAuthProvider::Outlook,
                    cid,
                    csec,
                    refresh_token,
                    Some("https://graph.microsoft.com/User.Read"),
                )
                .await
                {
                    Ok(token) => {
                        download_image_as_data_uri(
                            &client,
                            OUTLOOK_PHOTO_URL,
                            Some(&token.access_token),
                        )
                        .await
                    }
                    Err(_) => None,
                }
            } else {
                None
            }
        }
        _ => None,
    };

    if provider_avatar.is_some() {
        return provider_avatar;
    }

    fetch_gravatar(&client, &account.email).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravatar_url_normalizes_email_with_sha256() {
        let url_a = gravatar_url_for_email("  Alice@Example.COM ");
        let url_b = gravatar_url_for_email("alice@example.com");
        assert_eq!(url_a, url_b);
        assert!(url_a.starts_with("https://www.gravatar.com/avatar/"));
        assert!(url_a.ends_with("?s=96&d=404"));
        let hash = url_a
            .strip_prefix("https://www.gravatar.com/avatar/")
            .unwrap()
            .strip_suffix("?s=96&d=404")
            .unwrap();
        assert_eq!(hash.len(), 64);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }
}
