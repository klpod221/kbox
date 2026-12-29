// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use mail_parser::{Addr, MessageParser, MimeHeaders};

use crate::error::{KBoxError, Result};
use crate::models::{AttachmentMeta, EmailAddress, FolderRole, MessageDetail};

pub fn detect_folder_role(remote_name: &str, attrs: &[String]) -> FolderRole {
    for attr in attrs {
        match attr.to_ascii_lowercase().as_str() {
            "\\inbox" => return FolderRole::Inbox,
            "\\sent" => return FolderRole::Sent,
            "\\drafts" => return FolderRole::Drafts,
            "\\archive" | "\\all" => return FolderRole::Archive,
            "\\junk" | "\\spam" => return FolderRole::Spam,
            "\\trash" | "\\bin" => return FolderRole::Trash,
            _ => {}
        }
    }
    let lower = remote_name.to_ascii_lowercase();
    if lower == "inbox" {
        FolderRole::Inbox
    } else if lower.contains("sent") {
        FolderRole::Sent
    } else if lower.contains("draft") {
        FolderRole::Drafts
    } else if lower.contains("archive") {
        FolderRole::Archive
    } else if lower.contains("spam") || lower.contains("junk") {
        FolderRole::Spam
    } else if lower.contains("trash") || lower.contains("deleted") {
        FolderRole::Trash
    } else {
        FolderRole::Custom
    }
}

fn map_addresses(list: Option<&[Addr<'_>]>) -> Vec<EmailAddress> {
    let Some(addrs) = list else {
        return Vec::new();
    };
    addrs
        .iter()
        .filter_map(|a| {
            let address = a.address()?.to_string();
            let name = a.name().unwrap_or("").to_string();
            Some(EmailAddress { name, address })
        })
        .collect()
}

fn replace_case_insensitive(input: &str, needle: &str, replacement: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let needle_lower = needle.to_ascii_lowercase();
    if !lower.contains(&needle_lower) {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut idx = 0;
    while let Some(pos) = lower[idx..].find(&needle_lower) {
        let abs = idx + pos;
        out.push_str(&input[idx..abs]);
        out.push_str(replacement);
        idx = abs + needle_lower.len();
    }
    out.push_str(&input[idx..]);
    out
}

fn build_snippet(text: &str) -> String {
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = collapsed.chars();
    let truncated: String = chars.by_ref().take(160).collect();
    if chars.next().is_some() {
        format!("{truncated}...")
    } else {
        truncated
    }
}

pub fn parse_raw_message(
    account_id: &str,
    folder_id: &str,
    uid: u32,
    is_read: bool,
    is_starred: bool,
    raw: &[u8],
) -> Result<MessageDetail> {
    let parsed = MessageParser::default()
        .parse(raw)
        .ok_or_else(|| KBoxError::Imap("failed to parse RFC5322 message".into()))?;

    let msg_id = format!("{folder_id}:{uid}");
    let message_id_header = parsed.message_id().unwrap_or("").to_string();
    let thread_id = parsed
        .in_reply_to()
        .as_text()
        .or_else(|| parsed.message_id())
        .unwrap_or(&msg_id)
        .to_string();

    let from_list = map_addresses(parsed.from().and_then(|a| a.as_list()));
    let (from_name, from_addr) = from_list
        .first()
        .map(|a| (a.name.clone(), a.address.clone()))
        .unwrap_or_default();

    let to = map_addresses(parsed.to().and_then(|a| a.as_list()));
    let cc = map_addresses(parsed.cc().and_then(|a| a.as_list()));
    let subject = parsed.subject().unwrap_or("").to_string();
    let date_unix = parsed.date().map(|d| d.to_timestamp()).unwrap_or(0);

    let body_text = parsed
        .body_text(0)
        .map(|c| c.into_owned())
        .unwrap_or_default();
    let mut body_html = parsed.body_html(0).map(|c| c.into_owned());
    let mut calendar = None;

    let attachments: Vec<AttachmentMeta> = parsed
        .attachments()
        .enumerate()
        .map(|(idx, att)| {
            let content_type = att
                .content_type()
                .map(|ct| match ct.subtype() {
                    Some(sub) => format!("{}/{sub}", ct.ctype()),
                    None => ct.ctype().to_string(),
                })
                .unwrap_or_else(|| "application/octet-stream".to_string());
            let content_id = att.content_id().map(str::to_string);
            let filename = att
                .attachment_name()
                .unwrap_or("attachment")
                .to_string();

            // Parse first .ics calendar invite if present.
            if calendar.is_none()
                && (content_type.eq_ignore_ascii_case("text/calendar")
                    || filename.to_ascii_lowercase().ends_with(".ics"))
            {
                calendar = crate::ics::parse_ics(att.contents());
            }

            // Inline cid: image replacement for images <= 2 MB.
            if let (Some(html), Some(cid)) = (body_html.as_mut(), content_id.as_deref()) {
                let clean_cid = cid.trim().trim_matches(['<', '>']);
                if !clean_cid.is_empty()
                    && content_type.to_ascii_lowercase().starts_with("image/")
                    && att.contents().len() <= 2 * 1024 * 1024
                {
                    let data_uri = format!(
                        "data:{content_type};base64,{}",
                        STANDARD.encode(att.contents())
                    );
                    let needle = format!("cid:{clean_cid}");
                    *html = replace_case_insensitive(html, &needle, &data_uri);
                }
            }

            AttachmentMeta {
                id: format!("{msg_id}:att:{idx}"),
                message_id: msg_id.clone(),
                filename,
                content_type,
                size_bytes: att.contents().len() as u64,
                content_id,
            }
        })
        .collect();

    let snippet = build_snippet(if !body_text.is_empty() {
        &body_text
    } else {
        body_html.as_deref().unwrap_or("")
    });

    Ok(MessageDetail {
        id: msg_id,
        account_id: account_id.to_string(),
        folder_id: folder_id.to_string(),
        uid,
        message_id_header,
        thread_id,
        subject,
        from_name,
        from_addr,
        to,
        cc,
        date_unix,
        snippet,
        body_text,
        body_html,
        is_read,
        is_starred,
        has_attachments: !attachments.is_empty(),
        raw_size: raw.len() as u64,
        body_loaded: true,
        calendar,
        attachments,
    })
}

/// Parses raw RFC5322 headers into a lightweight `MessageDetail` with `body_loaded = false`.
pub fn parse_header_only_message(
    account_id: &str,
    folder_id: &str,
    uid: u32,
    is_read: bool,
    is_starred: bool,
    raw_headers: &[u8],
) -> Result<MessageDetail> {
    let mut buf = Vec::with_capacity(raw_headers.len() + 4);
    buf.extend_from_slice(raw_headers);
    if !buf.ends_with(b"\r\n\r\n") {
        buf.extend_from_slice(b"\r\n\r\n");
    }
    let parsed = MessageParser::default()
        .parse(&buf)
        .ok_or_else(|| KBoxError::Imap("failed to parse RFC5322 headers".into()))?;

    let msg_id = format!("{folder_id}:{uid}");
    let message_id_header = parsed.message_id().unwrap_or("").to_string();
    let thread_id = parsed
        .in_reply_to()
        .as_text()
        .or_else(|| parsed.message_id())
        .unwrap_or(&msg_id)
        .to_string();

    let from_list = map_addresses(parsed.from().and_then(|a| a.as_list()));
    let (from_name, from_addr) = from_list
        .first()
        .map(|a| (a.name.clone(), a.address.clone()))
        .unwrap_or_default();

    let to = map_addresses(parsed.to().and_then(|a| a.as_list()));
    let cc = map_addresses(parsed.cc().and_then(|a| a.as_list()));
    let subject = parsed.subject().unwrap_or("").to_string();
    let date_unix = parsed.date().map(|d| d.to_timestamp()).unwrap_or(0);
    let raw_lower = String::from_utf8_lossy(raw_headers).to_ascii_lowercase();
    let has_attachments = raw_lower.contains("multipart/mixed");

    Ok(MessageDetail {
        id: msg_id,
        account_id: account_id.to_string(),
        folder_id: folder_id.to_string(),
        uid,
        message_id_header,
        thread_id,
        subject,
        from_name,
        from_addr,
        to,
        cc,
        date_unix,
        snippet: String::new(),
        body_text: String::new(),
        body_html: None,
        is_read,
        is_starred,
        has_attachments,
        raw_size: raw_headers.len() as u64,
        body_loaded: false,
        calendar: None,
        attachments: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multipart_message_with_attachment_and_reply_header() {
        let raw = concat!(
            "From: Alice <alice@example.com>\r\n",
            "To: Bob <bob@example.com>\r\n",
            "Subject: Project Update\r\n",
            "Message-ID: <msg-2@example.com>\r\n",
            "In-Reply-To: <msg-1@example.com>\r\n",
            "Date: Mon, 29 Dec 2026 09:00:00 +0000\r\n",
            "MIME-Version: 1.0\r\n",
            "Content-Type: multipart/mixed; boundary=\"bnd\"\r\n",
            "\r\n",
            "--bnd\r\n",
            "Content-Type: multipart/alternative; boundary=\"alt\"\r\n",
            "\r\n",
            "--alt\r\n",
            "Content-Type: text/plain; charset=utf-8\r\n",
            "\r\n",
            "Hello Bob, see attached.\r\n",
            "--alt\r\n",
            "Content-Type: text/html; charset=utf-8\r\n",
            "\r\n",
            "<p>Hello <b>Bob</b>, see attached.</p>\r\n",
            "--alt--\r\n",
            "--bnd\r\n",
            "Content-Type: text/plain; name=\"notes.txt\"\r\n",
            "Content-Disposition: attachment; filename=\"notes.txt\"\r\n",
            "\r\n",
            "sample attachment bytes\r\n",
            "--bnd--\r\n"
        );

        let detail = parse_raw_message("acc-1", "fld-1", 42, false, true, raw.as_bytes()).unwrap();
        assert_eq!(detail.uid, 42);
        assert_eq!(detail.subject, "Project Update");
        assert_eq!(detail.from_name, "Alice");
        assert_eq!(detail.from_addr, "alice@example.com");
        assert_eq!(detail.to.len(), 1);
        assert_eq!(detail.thread_id, "msg-1@example.com");
        assert!(detail.body_text.contains("Hello Bob"));
        assert!(detail.body_html.as_deref().unwrap_or("").contains("<b>Bob</b>"));
        assert!(detail.has_attachments);
        assert_eq!(detail.attachments.len(), 1);
        assert_eq!(detail.attachments[0].filename, "notes.txt");
        assert!(!detail.is_read);
        assert!(detail.is_starred);
        assert!(detail.body_loaded);
    }

    #[test]
    fn parses_header_only_message_without_body() {
        let headers = concat!(
            "From: Carol <carol@example.com>\r\n",
            "To: Dave <dave@example.com>\r\n",
            "Subject: Header Only\r\n",
            "Message-ID: <hdr-1@example.com>\r\n",
            "Date: Mon, 29 Dec 2026 09:00:00 +0000\r\n",
            "Content-Type: multipart/mixed; boundary=\"x\"\r\n"
        );
        let detail =
            parse_header_only_message("acc-1", "fld-1", 7, true, false, headers.as_bytes()).unwrap();
        assert!(!detail.body_loaded);
        assert_eq!(detail.subject, "Header Only");
        assert_eq!(detail.from_name, "Carol");
        assert_eq!(detail.from_addr, "carol@example.com");
        assert!(detail.has_attachments);
        assert!(detail.body_text.is_empty());
        assert!(detail.body_html.is_none());
    }

    #[test]
    fn resolves_inline_cid_images_to_data_uris() {
        let raw = concat!(
            "From: Bank <no-reply@bank.example>\r\n",
            "To: User <user@example.com>\r\n",
            "Subject: Logo\r\n",
            "MIME-Version: 1.0\r\n",
            "Content-Type: multipart/related; boundary=\"rel\"\r\n",
            "\r\n",
            "--rel\r\n",
            "Content-Type: text/html; charset=utf-8\r\n",
            "\r\n",
            "<p><img src=\"cid:logo123@bank\" alt=\"logo\"></p>\r\n",
            "--rel\r\n",
            "Content-Type: image/png; name=\"logo.png\"\r\n",
            "Content-ID: <logo123@bank>\r\n",
            "Content-Disposition: inline; filename=\"logo.png\"\r\n",
            "\r\n",
            "PNGDATA\r\n",
            "--rel--\r\n"
        );
        let detail = parse_raw_message("acc-1", "fld-1", 9, false, false, raw.as_bytes()).unwrap();
        let html = detail.body_html.unwrap();
        assert!(!html.contains("cid:logo123@bank"));
        assert!(html.contains("data:image/png;base64,"));
    }
}
