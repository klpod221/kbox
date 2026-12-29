// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use url::Url;

use crate::error::{KBoxError, Result};
use crate::oauth::pkce::PkcePair;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OAuthProvider {
    Gmail,
    Outlook,
}

#[derive(Debug, Clone, Copy)]
pub struct OAuthProviderEndpoints {
    pub auth_url: &'static str,
    pub token_url: &'static str,
    pub scopes: &'static str,
}

pub fn endpoints_for(provider: OAuthProvider) -> OAuthProviderEndpoints {
    match provider {
        OAuthProvider::Gmail => OAuthProviderEndpoints {
            auth_url: "https://accounts.google.com/o/oauth2/v2/auth",
            token_url: "https://oauth2.googleapis.com/token",
            scopes: "https://mail.google.com/ email profile",
        },
        OAuthProvider::Outlook => OAuthProviderEndpoints {
            auth_url: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize",
            token_url: "https://login.microsoftonline.com/common/oauth2/v2.0/token",
            scopes: "offline_access https://outlook.office.com/IMAP.AccessAsUser.All https://outlook.office.com/SMTP.Send User.Read",
        },
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default = "default_expires_in")]
    pub expires_in: i64,
}

fn default_expires_in() -> i64 {
    3600
}

pub fn build_authorize_url(
    provider: OAuthProvider,
    client_id: &str,
    redirect_uri: &str,
    pkce: &PkcePair,
    login_hint: Option<&str>,
) -> Result<String> {
    if client_id.trim().is_empty() {
        return Err(KBoxError::InvalidInput("OAuth Client ID is required".into()));
    }
    let ep = endpoints_for(provider);
    let mut url = Url::parse(ep.auth_url)
        .map_err(|e| KBoxError::OAuth(format!("invalid authorize URL: {e}")))?;

    {
        let mut q = url.query_pairs_mut();
        q.append_pair("response_type", "code");
        q.append_pair("client_id", client_id.trim());
        q.append_pair("redirect_uri", redirect_uri);
        q.append_pair("scope", ep.scopes);
        q.append_pair("code_challenge", &pkce.challenge);
        q.append_pair("code_challenge_method", "S256");
        q.append_pair("state", &pkce.state);
        if let OAuthProvider::Gmail = provider {
            q.append_pair("access_type", "offline");
            q.append_pair("prompt", "consent");
        }
        if let Some(hint) = login_hint.map(str::trim).filter(|s| !s.is_empty()) {
            q.append_pair("login_hint", hint);
        }
    }

    Ok(url.to_string())
}

pub async fn exchange_code(
    provider: OAuthProvider,
    client_id: &str,
    client_secret: Option<&str>,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
) -> Result<TokenResponse> {
    let ep = endpoints_for(provider);
    let mut form = vec![
        ("grant_type", "authorization_code"),
        ("client_id", client_id.trim()),
        ("code", code),
        ("redirect_uri", redirect_uri),
        ("code_verifier", code_verifier),
    ];
    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        form.push(("client_secret", secret));
    }

    let client = reqwest::Client::new();
    let resp = client
        .post(ep.token_url)
        .form(&form)
        .send()
        .await
        .map_err(|e| KBoxError::Http(format!("token exchange failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(KBoxError::OAuth(format!(
            "token exchange returned {status}: {body}"
        )));
    }

    resp.json::<TokenResponse>()
        .await
        .map_err(|e| KBoxError::OAuth(format!("invalid token response JSON: {e}")))
}

pub async fn refresh_access_token(
    provider: OAuthProvider,
    client_id: &str,
    client_secret: Option<&str>,
    refresh_token: &str,
) -> Result<TokenResponse> {
    refresh_access_token_with_scope(provider, client_id, client_secret, refresh_token, None).await
}

pub async fn refresh_access_token_with_scope(
    provider: OAuthProvider,
    client_id: &str,
    client_secret: Option<&str>,
    refresh_token: &str,
    scope: Option<&str>,
) -> Result<TokenResponse> {
    let ep = endpoints_for(provider);
    let mut form = vec![
        ("grant_type", "refresh_token"),
        ("client_id", client_id.trim()),
        ("refresh_token", refresh_token),
    ];
    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        form.push(("client_secret", secret));
    }
    if let Some(sc) = scope.map(str::trim).filter(|s| !s.is_empty()) {
        form.push(("scope", sc));
    }

    let client = reqwest::Client::new();
    let resp = client
        .post(ep.token_url)
        .form(&form)
        .send()
        .await
        .map_err(|e| KBoxError::Http(format!("token refresh failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        return Err(KBoxError::OAuth(format!(
            "token refresh returned {status}: {body}"
        )));
    }

    resp.json::<TokenResponse>()
        .await
        .map_err(|e| KBoxError::OAuth(format!("invalid refresh response JSON: {e}")))
}
