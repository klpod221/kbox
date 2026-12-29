// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::{Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::{Credentials, Mechanism};
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;

use crate::error::{KBoxError, Result};
use crate::imap::client::ensure_rustls_provider;
use crate::models::{Account, AccountSecret};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutgoingAttachment {
    pub filename: String,
    pub content_type: String,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutgoingEmail {
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body_text: String,
    pub body_html: Option<String>,
    pub in_reply_to: Option<String>,
    pub references: Option<String>,
    pub attachments: Vec<OutgoingAttachment>,
}

fn parse_mailbox(name: Option<&str>, email: &str) -> Result<Mailbox> {
    let addr = email
        .trim()
        .parse()
        .map_err(|e| KBoxError::InvalidInput(format!("invalid email address '{email}': {e}")))?;
    Ok(Mailbox::new(
        name.map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
        addr,
    ))
}

pub fn build_mime_message(
    from_name: &str,
    from_email: &str,
    email: &OutgoingEmail,
) -> Result<Message> {
    let mut builder = Message::builder()
        .from(parse_mailbox(Some(from_name), from_email)?)
        .subject(email.subject.clone());

    for addr in &email.to {
        if !addr.trim().is_empty() {
            builder = builder.to(parse_mailbox(None, addr)?);
        }
    }
    for addr in &email.cc {
        if !addr.trim().is_empty() {
            builder = builder.cc(parse_mailbox(None, addr)?);
        }
    }
    for addr in &email.bcc {
        if !addr.trim().is_empty() {
            builder = builder.bcc(parse_mailbox(None, addr)?);
        }
    }
    if let Some(reply_to) = email.in_reply_to.as_deref().filter(|s| !s.trim().is_empty()) {
        builder = builder.in_reply_to(reply_to.to_string());
    }
    if let Some(refs) = email.references.as_deref().filter(|s| !s.trim().is_empty()) {
        builder = builder.references(refs.to_string());
    }

    let body_part = if let Some(html) = email.body_html.as_deref().filter(|s| !s.is_empty()) {
        MultiPart::alternative_plain_html(email.body_text.clone(), html.to_string())
    } else {
        MultiPart::mixed().singlepart(
            SinglePart::builder()
                .header(ContentType::TEXT_PLAIN)
                .body(email.body_text.clone()),
        )
    };

    let msg = if email.attachments.is_empty() {
        builder.multipart(body_part)
    } else {
        let mut mixed = MultiPart::mixed().multipart(body_part);
        for att in &email.attachments {
            let ct = ContentType::parse(&att.content_type)
                .unwrap_or_else(|_| ContentType::parse("application/octet-stream").unwrap());
            let part = Attachment::new(att.filename.clone()).body(att.data.clone(), ct);
            mixed = mixed.singlepart(part);
        }
        builder.multipart(mixed)
    };

    msg.map_err(|e| KBoxError::Smtp(format!("failed to build MIME message: {e}")))
}

pub async fn send_email(
    account: &Account,
    secret: &AccountSecret,
    email: &OutgoingEmail,
) -> Result<Vec<u8>> {
    ensure_rustls_provider();
    let message = build_mime_message(&account.display_name, &account.email, email)?;
    let raw = message.formatted();

    let mut transport_builder = if account.smtp_tls {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&account.smtp_host)
            .map_err(|e| KBoxError::Smtp(format!("SMTP relay init failed: {e}")))?
    } else if account.smtp_host == "127.0.0.1" || account.smtp_host == "localhost" {
        AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&account.smtp_host)
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&account.smtp_host)
            .map_err(|e| KBoxError::Smtp(format!("SMTP STARTTLS init failed: {e}")))?
    };

    transport_builder = transport_builder.port(account.smtp_port);

    match secret {
        AccountSecret::Password { smtp_password, .. } => {
            transport_builder = transport_builder
                .credentials(Credentials::new(account.email.clone(), smtp_password.clone()));
        }
        AccountSecret::OAuth2 { access_token, .. } => {
            transport_builder = transport_builder
                .authentication(vec![Mechanism::Xoauth2])
                .credentials(Credentials::new(account.email.clone(), access_token.clone()));
        }
    }

    let transport = transport_builder.build();
    timeout(Duration::from_secs(30), transport.send(message))
        .await
        .map_err(|_| KBoxError::Smtp("SMTP send timed out after 30s".to_string()))?
        .map_err(|e| KBoxError::Smtp(format!("SMTP send failed: {e}")))?;

    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_multipart_mime_with_html_attachment_and_threading_headers() {
        let email = OutgoingEmail {
            to: vec!["bob@example.com".into()],
            cc: vec!["carol@example.com".into()],
            bcc: vec![],
            subject: "Re: Milestone 2".into(),
            body_text: "Plain body".into(),
            body_html: Some("<p>HTML body</p>".into()),
            in_reply_to: Some("<orig-1@example.com>".into()),
            references: Some("<orig-0@example.com> <orig-1@example.com>".into()),
            attachments: vec![OutgoingAttachment {
                filename: "report.txt".into(),
                content_type: "text/plain".into(),
                data: b"hello world".to_vec(),
            }],
        };

        let msg = build_mime_message("Alice", "alice@example.com", &email).unwrap();
        let raw = String::from_utf8(msg.formatted()).unwrap();
        assert!(raw.contains("In-Reply-To: <orig-1@example.com>"));
        assert!(raw.contains("References: <orig-0@example.com> <orig-1@example.com>"));
        assert!(raw.contains("filename=\"report.txt\""));
        assert!(raw.contains("Plain body"));
        assert!(raw.contains("<p>HTML body</p>"));
    }
}
