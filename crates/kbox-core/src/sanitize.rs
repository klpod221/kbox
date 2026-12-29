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

/// Strips dangerous CSS constructs and optionally blocks remote `url(http...)` references.
fn sanitize_css(css: &str, allow_remote_images: bool, blocked_remote: &AtomicBool) -> String {
    let mut cleaned = css.replace("</style", "").replace("<script", "");

    for needle in [
        "expression(",
        "javascript:",
        "vbscript:",
        "@import",
        "behavior:",
        "-moz-binding",
    ] {
        cleaned = strip_case_insensitive(&cleaned, needle);
    }

    // Neutralize fixed positioning so email cannot overlay reader controls.
    cleaned = strip_position_fixed(&cleaned);

    // Handle CSS url(...) referencing remote http/https images.
    sanitize_css_urls(&cleaned, allow_remote_images, blocked_remote)
}

fn strip_case_insensitive(input: &str, needle: &str) -> String {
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
        idx = abs + needle_lower.len();
    }
    out.push_str(&input[idx..]);
    out
}

fn strip_position_fixed(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    if !lower.contains("fixed") {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut idx = 0;
    while let Some(pos) = lower[idx..].find("position") {
        let abs = idx + pos;
        let rest = &lower[abs..];
        if let Some(semi_rel) = rest.find(';').or(Some(rest.len())) {
            let decl = &rest[..semi_rel];
            if decl.contains("fixed") {
                out.push_str(&input[idx..abs]);
                idx = abs + semi_rel + usize::from(abs + semi_rel < input.len());
                continue;
            }
        }
        out.push_str(&input[idx..abs + 8]);
        idx = abs + 8;
    }
    out.push_str(&input[idx..]);
    out
}

fn sanitize_css_urls(input: &str, allow_remote_images: bool, blocked_remote: &AtomicBool) -> String {
    let lower = input.to_ascii_lowercase();
    if !lower.contains("url(") {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let mut idx = 0;
    while let Some(pos) = lower[idx..].find("url(") {
        let abs = idx + pos;
        out.push_str(&input[idx..abs]);
        if let Some(close_rel) = input[abs + 4..].find(')') {
            let inner = input[abs + 4..abs + 4 + close_rel]
                .trim()
                .trim_matches(['\'', '"']);
            if is_remote_url(inner) {
                blocked_remote.store(true, Ordering::Relaxed);
                if allow_remote_images {
                    out.push_str(&input[abs..abs + 4 + close_rel + 1]);
                } else {
                    out.push_str("none");
                }
            } else {
                out.push_str(&input[abs..abs + 4 + close_rel + 1]);
            }
            idx = abs + 4 + close_rel + 1;
        } else {
            out.push_str(&input[abs..abs + 4]);
            idx = abs + 4;
        }
    }
    out.push_str(&input[idx..]);
    out
}

/// Extracts `<style>...</style>` blocks prior to `ammonia::clean` so safe email
/// stylesheets can be preserved inside `<head>`.
fn extract_style_blocks(raw_html: &str) -> (String, Vec<String>) {
    let lower = raw_html.to_ascii_lowercase();
    let mut styles = Vec::new();
    let mut stripped = String::with_capacity(raw_html.len());
    let mut idx = 0;

    while let Some(open_rel) = lower[idx..].find("<style") {
        let open_abs = idx + open_rel;
        stripped.push_str(&raw_html[idx..open_abs]);

        let Some(gt_rel) = lower[open_abs..].find('>') else {
            idx = open_abs;
            break;
        };
        let content_start = open_abs + gt_rel + 1;
        let Some(close_rel) = lower[content_start..].find("</style>") else {
            idx = raw_html.len();
            break;
        };
        let content_end = content_start + close_rel;
        styles.push(raw_html[content_start..content_end].to_string());
        idx = content_end + "</style>".len();
    }
    stripped.push_str(&raw_html[idx..]);
    (stripped, styles)
}

pub fn sanitize_email_html(raw_html: &str, allow_remote_images: bool) -> SanitizedHtml {
    let blocked_remote = Arc::new(AtomicBool::new(false));
    let blocked_flag = Arc::clone(&blocked_remote);

    let (without_styles, raw_styles) = extract_style_blocks(raw_html);
    let sanitized_styles: Vec<String> = raw_styles
        .into_iter()
        .map(|css| sanitize_css(&css, allow_remote_images, &blocked_remote))
        .filter(|s| !s.trim().is_empty())
        .collect();

    let tags: HashSet<&'static str> = [
        "p", "div", "span", "br", "hr", "a", "b", "strong", "i", "em", "u", "s", "small", "sub",
        "sup", "ul", "ol", "li", "dl", "dt", "dd", "blockquote", "pre", "code", "h1", "h2", "h3",
        "h4", "h5", "h6", "table", "caption", "colgroup", "col", "thead", "tbody", "tfoot", "tr",
        "th", "td", "img", "figure", "figcaption", "center", "font",
    ]
    .into_iter()
    .collect();

    let generic_attrs = [
        "title",
        "dir",
        "lang",
        "style",
        "class",
        "id",
        "align",
        "valign",
        "bgcolor",
        "width",
        "height",
    ];

    let mut builder = ammonia::Builder::default();
    builder
        .tags(tags)
        .link_rel(Some("noopener noreferrer"))
        .add_generic_attributes(&generic_attrs)
        .add_tag_attributes("img", &["src", "alt", "border"])
        .add_tag_attributes("a", &["href", "name"])
        .add_tag_attributes("table", &["border", "cellpadding", "cellspacing"])
        .add_tag_attributes("td", &["colspan", "rowspan", "nowrap"])
        .add_tag_attributes("th", &["colspan", "rowspan", "nowrap"])
        .add_tag_attributes("col", &["span"])
        .add_tag_attributes("colgroup", &["span"])
        .add_tag_attributes("font", &["color", "face", "size"])
        .attribute_filter(move |element, attribute, value| {
            if element == "img" && attribute == "src" && is_remote_url(value) {
                blocked_flag.store(true, Ordering::Relaxed);
                if !allow_remote_images {
                    return None;
                }
            }
            if attribute == "style" {
                let clean = sanitize_css(value, allow_remote_images, &blocked_flag);
                if clean.trim().is_empty() {
                    return None;
                }
                return Some(clean.into());
            }
            Some(value.into())
        });

    let clean_fragment = builder.clean(&without_styles).to_string();
    let has_remote_images = blocked_remote.load(Ordering::Relaxed);
    let extra_styles = if sanitized_styles.is_empty() {
        String::new()
    } else {
        format!("<style>{}</style>", sanitized_styles.join("\n"))
    };

    let html = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><base target=\"_blank\"><style>\
*{{box-sizing:border-box;}}\
body{{margin:0;padding:16px;font-family:system-ui,-apple-system,sans-serif;font-size:14px;line-height:1.55;color:#111827;background:#ffffff;word-break:break-word;overflow-wrap:break-word;overflow-x:auto;}}\
img{{max-width:100%;height:auto;}}\
table{{max-width:100%;}}\
:where(a){{color:#2563eb;}}\
blockquote{{margin:8px 0;padding-left:12px;border-left:3px solid #cbd5e1;color:#475569;}}\
pre{{overflow:auto;padding:10px;background:#f8fafc;border-radius:6px;}}\
</style>{extra_styles}</head><body>{clean_fragment}</body></html>"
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

    #[test]
    fn preserves_email_layout_styles_and_sanitizes_dangerous_css() {
        let input = r##"<style>.hdr{background:#8dc63f;color:#fff;} @import url(https://evil.example/a.css);</style><table width="100%" cellpadding="8" bgcolor="#f5f5f5"><tr><td class="hdr" style="font-weight:bold;background-image:url(https://cdn.example/bg.png);position:fixed;width:expression(alert(1))">VCB</td></tr></table>"##;
        let blocked = sanitize_email_html(input, false);
        assert!(blocked.html.contains(".hdr{background:#8dc63f;color:#fff;}"));
        assert!(blocked.html.contains("bgcolor=\"#f5f5f5\""));
        assert!(blocked.html.contains("cellpadding=\"8\""));
        assert!(blocked.html.contains("font-weight:bold"));
        assert!(!blocked.html.contains("@import"));
        assert!(!blocked.html.contains("expression("));
        assert!(!blocked.html.contains("position:fixed"));
        assert!(blocked.has_remote_images);
        assert!(!blocked.html.contains("cdn.example"));

        let allowed = sanitize_email_html(input, true);
        assert!(allowed.html.contains("cdn.example"));
    }
}
