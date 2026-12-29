// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

use crate::error::{KBoxError, Result};
use crate::oauth::pkce::verify_state;

const SUCCESS_HTML: &str = r#"<!doctype html>
<html>
<head><meta charset="utf-8"><title>KBox Authentication</title></head>
<body style="font-family:system-ui,sans-serif;background:#0d0d0d;color:#fff;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;">
  <div style="text-align:center;padding:24px;border:1px solid #2c2c32;border-radius:8px;background:#171717;">
    <h2 style="margin:0 0 8px;color:#f59e0b;">Authentication complete</h2>
    <p style="margin:0;color:#9ca3af;">You can close this tab and return to KBox.</p>
  </div>
</body>
</html>"#;

const ERROR_HTML: &str = r#"<!doctype html>
<html>
<head><meta charset="utf-8"><title>KBox Authentication Error</title></head>
<body style="font-family:system-ui,sans-serif;background:#0d0d0d;color:#fff;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;">
  <div style="text-align:center;padding:24px;border:1px solid #2c2c32;border-radius:8px;background:#171717;">
    <h2 style="margin:0 0 8px;color:#ef4444;">Authentication failed</h2>
    <p style="margin:0;color:#9ca3af;">Please close this tab and try again in KBox.</p>
  </div>
</body>
</html>"#;

pub struct LoopbackServer {
    listener: TcpListener,
    port: u16,
}

impl LoopbackServer {
    pub async fn bind() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        Ok(Self { listener, port })
    }

    pub fn redirect_uri(&self) -> String {
        format!("http://127.0.0.1:{}/callback", self.port)
    }

    pub async fn wait_for_code(self, expected_state: &str, timeout: Duration) -> Result<String> {
        let (mut socket, _) = tokio::time::timeout(timeout, self.listener.accept())
            .await
            .map_err(|_| KBoxError::OAuth("OAuth callback timed out".into()))??;

        let mut buf = vec![0u8; 4096];
        let n = socket.read(&mut buf).await?;
        let req = String::from_utf8_lossy(&buf[..n]);
        let request_line = req.lines().next().unwrap_or("");
        let path = request_line.split_whitespace().nth(1).unwrap_or("/");

        let parsed = Url::parse(&format!("http://127.0.0.1:{}{}", self.port, path))
            .map_err(|e| KBoxError::OAuth(format!("invalid callback URL: {e}")))?;

        let mut code = None;
        let mut state = None;
        let mut err = None;

        for (k, v) in parsed.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.into_owned()),
                "state" => state = Some(v.into_owned()),
                "error" => err = Some(v.into_owned()),
                _ => {}
            }
        }

        let result = if let Some(e) = err {
            Err(KBoxError::OAuth(format!("provider returned error: {e}")))
        } else {
            let received_state = state.unwrap_or_default();
            verify_state(expected_state, &received_state)?;
            code.ok_or_else(|| KBoxError::OAuth("missing authorization code".into()))
        };

        let body = if result.is_ok() {
            SUCCESS_HTML
        } else {
            ERROR_HTML
        };
        let status = if result.is_ok() {
            "200 OK"
        } else {
            "400 Bad Request"
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = socket.write_all(response.as_bytes()).await;
        let _ = socket.shutdown().await;

        result
    }
}
