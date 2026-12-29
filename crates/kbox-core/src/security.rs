// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Safe,
    Warning,
    Danger,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachmentRisk {
    pub level: RiskLevel,
    pub reasons: Vec<String>,
}

const DANGEROUS_EXTS: &[&str] = &[
    "exe", "msi", "bat", "cmd", "com", "scr", "pif", "vbs", "vbe", "js", "jse", "wsf", "wsh",
    "ps1", "psm1", "sh", "bash", "appimage", "run", "deb", "rpm", "dmg", "pkg", "apk", "jar",
    "hta", "lnk", "reg", "dll", "so", "dylib", "iso", "img",
];

const WARNING_EXTS: &[&str] = &[
    "docm", "xlsm", "pptm", "dotm", "xltm", "html", "htm", "svg",
];

const DECOY_EXTS: &[&str] = &[
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "jpg", "jpeg", "png", "gif", "txt",
];

fn upgrade_level(current: &mut RiskLevel, next: RiskLevel) {
    let rank = |l: RiskLevel| match l {
        RiskLevel::Safe => 0,
        RiskLevel::Warning => 1,
        RiskLevel::Danger => 2,
    };
    if rank(next) > rank(*current) {
        *current = next;
    }
}

fn has_bidi_spoof(name: &str) -> bool {
    name.chars().any(|c| {
        matches!(
            c,
            '\u{202E}' | '\u{202D}' | '\u{2066}'..='\u{2069}'
        )
    })
}

fn file_extension_lower(filename: &str) -> Option<String> {
    let name = filename.trim();
    let (_, ext) = name.rsplit_once('.')?;
    let clean = ext.trim().to_ascii_lowercase();
    (!clean.is_empty()).then_some(clean)
}

/// Inspects an attachment filename for spoofing characters, dangerous/macro extensions,
/// and disguised double extensions (e.g. `invoice.pdf.exe`).
pub fn inspect_attachment_filename(filename: &str) -> AttachmentRisk {
    let mut level = RiskLevel::Safe;
    let mut reasons = Vec::new();

    if has_bidi_spoof(filename) {
        upgrade_level(&mut level, RiskLevel::Danger);
        reasons.push(
            "Contains hidden right-to-left Unicode characters used to spoof file extensions."
                .to_string(),
        );
    }

    if let Some(ext) = file_extension_lower(filename) {
        if DANGEROUS_EXTS.contains(&ext.as_str()) {
            upgrade_level(&mut level, RiskLevel::Danger);
            reasons.push(format!(
                "Executable or script file type (.{ext}) can harm your computer if opened."
            ));

            if let Some((stem, _)) = filename.trim().rsplit_once('.')
                && let Some(prev_ext) = file_extension_lower(stem)
                && DECOY_EXTS.contains(&prev_ext.as_str())
            {
                reasons.push(format!(
                    "Disguised double extension (.{prev_ext}.{ext}) detected."
                ));
            }
        } else if WARNING_EXTS.contains(&ext.as_str()) {
            upgrade_level(&mut level, RiskLevel::Warning);
            reasons.push(format!(
                "File type (.{ext}) may contain macros or active scripts."
            ));
        }
    }

    AttachmentRisk { level, reasons }
}

/// Inspects both filename and magic bytes of a downloaded attachment payload.
pub fn inspect_attachment_bytes(filename: &str, bytes: &[u8]) -> AttachmentRisk {
    let mut risk = inspect_attachment_filename(filename);

    let is_pe = bytes.starts_with(&[0x4D, 0x5A]);
    let is_elf = bytes.starts_with(&[0x7F, b'E', b'L', b'F']);
    let is_macho = bytes.starts_with(&[0xFE, 0xED, 0xFA, 0xCE])
        || bytes.starts_with(&[0xFE, 0xED, 0xFA, 0xCF])
        || bytes.starts_with(&[0xCE, 0xFA, 0xED, 0xFE])
        || bytes.starts_with(&[0xCF, 0xFA, 0xED, 0xFE])
        || bytes.starts_with(&[0xCA, 0xFE, 0xBA, 0xBE]);

    if is_pe {
        upgrade_level(&mut risk.level, RiskLevel::Danger);
        risk.reasons
            .push("File content matches a Windows executable binary (PE/MZ).".to_string());
    } else if is_elf {
        upgrade_level(&mut risk.level, RiskLevel::Danger);
        risk.reasons
            .push("File content matches a Linux executable binary (ELF).".to_string());
    } else if is_macho {
        upgrade_level(&mut risk.level, RiskLevel::Danger);
        risk.reasons
            .push("File content matches a macOS executable binary (Mach-O).".to_string());
    } else if bytes.starts_with(b"#!")
        && let Some(ext) = file_extension_lower(filename)
        && DECOY_EXTS.contains(&ext.as_str())
    {
        upgrade_level(&mut risk.level, RiskLevel::Danger);
        risk.reasons.push(format!(
            "File is named .{ext} but its content starts with an executable script header (#!)."
        ));
    }

    risk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspects_safe_warning_and_dangerous_attachments() {
        let safe = inspect_attachment_bytes("report.pdf", b"%PDF-1.7 sample");
        assert_eq!(safe.level, RiskLevel::Safe);
        assert!(safe.reasons.is_empty());

        let macro_doc = inspect_attachment_filename("budget.xlsm");
        assert_eq!(macro_doc.level, RiskLevel::Warning);

        let double_ext = inspect_attachment_filename("invoice.pdf.exe");
        assert_eq!(double_ext.level, RiskLevel::Danger);
        assert!(double_ext.reasons.iter().any(|r| r.contains("double extension")));

        let spoof = inspect_attachment_filename("photo\u{202E}gpj.exe");
        assert_eq!(spoof.level, RiskLevel::Danger);
        assert!(spoof.reasons.iter().any(|r| r.contains("Unicode")));

        let disguised_elf = inspect_attachment_bytes("statement.pdf", b"\x7FELFbinary");
        assert_eq!(disguised_elf.level, RiskLevel::Danger);
        assert!(disguised_elf.reasons.iter().any(|r| r.contains("ELF")));

        let disguised_pe = inspect_attachment_bytes("photo.png", b"MZ\x90\x00");
        assert_eq!(disguised_pe.level, RiskLevel::Danger);
        assert!(disguised_pe.reasons.iter().any(|r| r.contains("PE/MZ")));
    }
}
