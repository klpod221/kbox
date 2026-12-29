// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarInvite {
    pub summary: String,
    pub start: String,
    pub end: String,
    pub location: String,
    pub organizer: String,
    pub description: String,
}

fn unfold_ics(raw: &str) -> Vec<String> {
    let normalized = raw.replace("\r\n", "\n");
    let mut lines: Vec<String> = Vec::new();
    for line in normalized.split('\n') {
        if let Some(rest) = line.strip_prefix(' ').or_else(|| line.strip_prefix('\t')) {
            if let Some(last) = lines.last_mut() {
                last.push_str(rest);
            }
        } else {
            lines.push(line.to_string());
        }
    }
    lines
}

fn format_ics_datetime(raw: &str) -> String {
    let val = raw.trim().trim_end_matches('Z');
    // Basic YYYYMMDDTHHMMSS
    if val.len() >= 13 && val.as_bytes().get(8) == Some(&b'T') {
        let y = &val[0..4];
        let m = &val[4..6];
        let d = &val[6..8];
        let hh = &val[9..11];
        let mm = &val[11..13];
        let suffix = if raw.trim().ends_with('Z') { " UTC" } else { "" };
        return format!("{y}-{m}-{d} {hh}:{mm}{suffix}");
    }
    // All-day YYYYMMDD
    if val.len() == 8 && val.chars().all(|c| c.is_ascii_digit()) {
        return format!("{}-{}-{}", &val[0..4], &val[4..6], &val[6..8]);
    }
    raw.trim().to_string()
}

fn parse_organizer(key_part: &str, value_part: &str) -> String {
    let addr = value_part
        .trim()
        .strip_prefix("mailto:")
        .or_else(|| value_part.trim().strip_prefix("MAILTO:"))
        .unwrap_or(value_part.trim());
    for param in key_part.split(';').skip(1) {
        if let Some(cn) = param
            .strip_prefix("CN=")
            .or_else(|| param.strip_prefix("cn="))
        {
            let clean = cn.trim().trim_matches('"');
            if !clean.is_empty() {
                return if addr.is_empty() {
                    clean.to_string()
                } else {
                    format!("{clean} <{addr}>")
                };
            }
        }
    }
    addr.to_string()
}

fn unescape_ics_text(input: &str) -> String {
    input
        .replace("\\n", "\n")
        .replace("\\N", "\n")
        .replace("\\,", ",")
        .replace("\\;", ";")
        .replace("\\\\", "\\")
}

/// Parses the first `VEVENT` inside an RFC 5545 `.ics` payload.
pub fn parse_ics(raw: &[u8]) -> Option<CalendarInvite> {
    let text = String::from_utf8_lossy(raw);
    let lines = unfold_ics(&text);
    let mut in_event = false;
    let mut summary = String::new();
    let mut start = String::new();
    let mut end = String::new();
    let mut location = String::new();
    let mut organizer = String::new();
    let mut description = String::new();

    for line in lines {
        let upper = line.trim().to_ascii_uppercase();
        if upper == "BEGIN:VEVENT" {
            in_event = true;
            continue;
        }
        if upper == "END:VEVENT" {
            if in_event {
                break;
            }
            continue;
        }
        if !in_event {
            continue;
        }
        let Some((key_part, value_part)) = line.split_once(':') else {
            continue;
        };
        let prop_name = key_part
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_uppercase();
        match prop_name.as_str() {
            "SUMMARY" => summary = unescape_ics_text(value_part.trim()),
            "DTSTART" => start = format_ics_datetime(value_part),
            "DTEND" => end = format_ics_datetime(value_part),
            "LOCATION" => location = unescape_ics_text(value_part.trim()),
            "ORGANIZER" => organizer = parse_organizer(key_part, value_part),
            "DESCRIPTION" => description = unescape_ics_text(value_part.trim()),
            _ => {}
        }
    }

    if summary.is_empty() {
        return None;
    }

    Some(CalendarInvite {
        summary,
        start,
        end,
        location,
        organizer,
        description,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vevent_calendar_invite() {
        let ics = concat!(
            "BEGIN:VCALENDAR\r\n",
            "BEGIN:VEVENT\r\n",
            "SUMMARY:KBox 1.0 Launch\r\n",
            " Sync\r\n",
            "DTSTART:20261230T090000Z\r\n",
            "DTEND:20261230T100000Z\r\n",
            "LOCATION:Google Meet\r\n",
            "ORGANIZER;CN=\"Alice Nguyen\":mailto:alice@example.com\r\n",
            "DESCRIPTION:Release checklist\\nVerify builds\r\n",
            "END:VEVENT\r\n",
            "END:VCALENDAR\r\n"
        );
        let invite = parse_ics(ics.as_bytes()).unwrap();
        assert_eq!(invite.summary, "KBox 1.0 LaunchSync");
        assert_eq!(invite.start, "2026-12-30 09:00 UTC");
        assert_eq!(invite.end, "2026-12-30 10:00 UTC");
        assert_eq!(invite.location, "Google Meet");
        assert_eq!(invite.organizer, "Alice Nguyen <alice@example.com>");
        assert_eq!(invite.description, "Release checklist\nVerify builds");
    }
}
