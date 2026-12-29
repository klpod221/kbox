// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedHtml {
    pub html: String,
    pub has_remote_images: bool,
}

fn is_remote_url(value: &str) -> bool {
    let lower = value.trim().to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

pub fn sanitize_email_html(raw_html: &str, allow_remote_images: bool) -> SanitizedHtml {
    let blocked_remote = Arc::new(AtomicBool::new(false));
    let blocked_flag = Arc::clone(&blocked_remote);

    let tags: HashSet<&'static str> = [
        "p", "div", "span", "br", "hr", "a", "b", "strong", "i", "em", "u", "s", "ul", "ol",
        "li", "blockquote", "pre", "code", "h1", "h2", "h3", "h4", "h5", "h6", "table", "thead",
        "tbody", "tr", "th", "td", "img", "figure", "figcaption",
    ]
    .into_iter()
    .collect();

    let mut builder = ammonia::Builder::default();
    builder
        .tags(tags)
        .link_rel(Some("noopener noreferrer"))
        .add_generic_attributes(&["title", "dir", "lang"])
        .add_tag_attributes("img", &["src", "alt", "width", "height"])
        .add_tag_attributes("a", &["href", "title"])
        .add_tag_attributes("td", &["colspan", "rowspan", "align"])
        .add_tag_attributes("th", &["colspan", "rowspan", "align"])
        .attribute_filter(move |element, attribute, value| {
            if element == "img" && attribute == "src" && is_remote_url(value) {
                blocked_flag.store(true, Ordering::Relaxed);
                if !allow_remote_images {
                    return None;
                }
            }
            Some(value.into())
        });

    let clean_fragment = builder.clean(raw_html).to_string();
    let has_remote_images = blocked_remote.load(Ordering::Relaxed);

    let html = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><base target=\"_blank\"><style>\
body{{margin:0;padding:16px;font-family:system-ui,-apple-system,sans-serif;font-size:14px;line-height:1.55;color:#111827;background:#ffffff;word-break:break-word;}}\
img{{max-width:100%;height:auto;}}\
a{{color:#d97706;}}\
blockquote{{margin:8px 0;padding-left:12px;border-left:3px solid #cbd5e1;color:#475569;}}\
pre{{overflow:auto;padding:10px;background:#f8fafc;border-radius:6px;}}\
</style></head><body>{clean_fragment}</body></html>"
    );

    SanitizedHtml {
        html,
        has_remote_images,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_scripts_event_handlers_and_javascript_urls() {
        let input = r#"<div><script>alert(1)</script><p onclick="evil()">Hi</p><a href="javascript:alert(2)">Click</a></div>"#;
        let out = sanitize_email_html(input, false);
        assert!(!out.html.contains("<script"));
        assert!(!out.html.contains("onclick"));
        assert!(!out.html.contains("javascript:"));
        assert!(out.html.contains("Hi"));
    }

    #[test]
    fn blocks_remote_images_by_default_and_reports_flag() {
        let input = r#"<p>Hello</p><img src="https://tracker.example/pixel.png" alt="tracker">"#;
        let blocked = sanitize_email_html(input, false);
        assert!(blocked.has_remote_images);
        assert!(!blocked.html.contains("tracker.example"));

        let allowed = sanitize_email_html(input, true);
        assert!(allowed.has_remote_images);
        assert!(allowed.html.contains("https://tracker.example/pixel.png"));
    }
}
