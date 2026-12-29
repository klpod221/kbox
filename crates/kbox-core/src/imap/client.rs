// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::io;
use std::pin::Pin;
use std::sync::{Arc, Once};
use std::task::{Context, Poll};
use std::time::Duration;

use async_imap::{Authenticator, Client, Session};
use futures_util::TryStreamExt;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::client::TlsStream;
use tokio_rustls::{TlsConnector, rustls};

use crate::error::{KBoxError, Result};
use crate::models::{Account, AccountSecret};

static RUSTLS_INIT: Once = Once::new();

pub fn ensure_rustls_provider() {
    RUSTLS_INIT.call_once(|| {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    });
}

#[derive(Debug)]
pub enum ImapStream {
    Tls(Box<TlsStream<TcpStream>>),
    Plain(TcpStream),
}

impl AsyncRead for ImapStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match &mut *self {
            Self::Tls(s) => Pin::new(&mut **s).poll_read(cx, buf),
            Self::Plain(s) => Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for ImapStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match &mut *self {
            Self::Tls(s) => Pin::new(&mut **s).poll_write(cx, buf),
            Self::Plain(s) => Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut *self {
            Self::Tls(s) => Pin::new(&mut **s).poll_flush(cx),
            Self::Plain(s) => Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match &mut *self {
            Self::Tls(s) => Pin::new(&mut **s).poll_shutdown(cx),
            Self::Plain(s) => Pin::new(s).poll_shutdown(cx),
        }
    }
}

struct XOAuth2Authenticator {
    user: String,
    access_token: String,
    sent: bool,
}

impl Authenticator for XOAuth2Authenticator {
    type Response = String;

    fn process(&mut self, _challenge: &[u8]) -> Self::Response {
        if self.sent {
            String::new()
        } else {
            self.sent = true;
            format!(
                "user={}\x01auth=Bearer {}\x01\x01",
                self.user, self.access_token
            )
        }
    }
}

fn build_tls_config() -> Result<rustls::ClientConfig> {
    ensure_rustls_provider();
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    Ok(rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| KBoxError::Imap(format!("TLS config error: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth())
}

pub async fn connect_imap(
    account: &Account,
    secret: &AccountSecret,
) -> Result<Session<ImapStream>> {
    timeout(Duration::from_secs(20), connect_imap_inner(account, secret))
        .await
        .map_err(|_| {
            KBoxError::Imap(format!(
                "IMAP connection to {}:{} timed out after 20s",
                account.imap_host, account.imap_port
            ))
        })?
}

async fn connect_imap_inner(
    account: &Account,
    secret: &AccountSecret,
) -> Result<Session<ImapStream>> {
    let addr = format!("{}:{}", account.imap_host, account.imap_port);
    let tcp = TcpStream::connect(&addr)
        .await
        .map_err(|e| KBoxError::Imap(format!("failed to connect to {addr}: {e}")))?;

    let stream = if account.imap_tls {
        let config = Arc::new(build_tls_config()?);
        let connector = TlsConnector::from(config);
        let server_name = ServerName::try_from(account.imap_host.clone())
            .map_err(|e| KBoxError::Imap(format!("invalid TLS host: {e}")))?;
        let tls = connector
            .connect(server_name, tcp)
            .await
            .map_err(|e| KBoxError::Imap(format!("TLS handshake failed: {e}")))?;
        ImapStream::Tls(Box::new(tls))
    } else {
        ImapStream::Plain(tcp)
    };

    let mut client = Client::new(stream);
    client
        .read_response()
        .await
        .ok_or_else(|| {
            KBoxError::Imap("IMAP server closed connection before greeting".to_string())
        })?
        .map_err(|e| KBoxError::Imap(format!("IMAP greeting failed: {e}")))?;

    let session = match secret {
        AccountSecret::Password { imap_password, .. } => client
            .login(&account.email, imap_password)
            .await
            .map_err(|(e, _)| KBoxError::Imap(format!("IMAP login failed: {e}")))?,
        AccountSecret::OAuth2 { access_token, .. } => {
            let auth = XOAuth2Authenticator {
                user: account.email.clone(),
                access_token: access_token.clone(),
                sent: false,
            };
            client
                .authenticate("XOAUTH2", auth)
                .await
                .map_err(|(e, _)| KBoxError::Imap(format!("IMAP XOAUTH2 failed: {e}")))?
        }
    };

    Ok(session)
}

pub async fn test_imap_connection(account: &Account, secret: &AccountSecret) -> Result<usize> {
    let mut session = connect_imap(account, secret).await?;
    let stream = session
        .list(Some(""), Some("*"))
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP LIST failed: {e}")))?;
    let folders: Vec<_> = stream
        .try_collect()
        .await
        .map_err(|e| KBoxError::Imap(format!("IMAP LIST collect failed: {e}")))?;
    let _ = session.logout().await;
    Ok(folders.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xoauth2_authenticator_sends_once_then_empty() {
        let mut auth = XOAuth2Authenticator {
            user: "user@example.com".to_string(),
            access_token: "tok123".to_string(),
            sent: false,
        };
        assert_eq!(
            auth.process(&[]),
            "user=user@example.com\x01auth=Bearer tok123\x01\x01"
        );
        assert_eq!(auth.process(b"{\"status\":\"400\"}"), "");
    }
}
