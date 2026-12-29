<div align="center">
    <img src="assets/logo.svg" alt="KBox Logo" width="96" />
    <h1>KBox: Modern Local-First Mail Client</h1>
    <p>A fast, calm desktop mail client built with Tauri v2, Vue 3, and Rust — featuring encrypted credential storage, SQLite FTS5 instant search, and unified Flat UI theming on top of <code>klpod221-kit</code>.</p>
    <img src="https://img.shields.io/github/last-commit/klpod221/kbox?style=for-the-badge&color=f59e0b&labelColor=111827" alt="Last Commit">
    <img src="https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg?style=for-the-badge&color=34d399&labelColor=111827" alt="License">
    <img src="https://img.shields.io/badge/Tauri-v2-24c8db?style=for-the-badge&labelColor=111827" alt="Tauri v2">
    <img src="https://img.shields.io/badge/Vue-3-42b883?style=for-the-badge&labelColor=111827" alt="Vue 3">
    <br/>
    <a href="https://github.com/sponsors/klpod221">
        <img src="https://img.shields.io/badge/Sponsor-GitHub-ea4aaa?style=for-the-badge&logo=github&labelColor=111827" alt="GitHub Sponsors">
    </a>
    <a href="https://www.buymeacoffee.com/klpod221">
        <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-ffdd00?style=for-the-badge&logo=buy-me-a-coffee&logoColor=black&labelColor=111827" alt="Buy Me a Coffee">
    </a>
</div>

## 📝 Description

**KBox** is a local-first desktop mail client in the **[klpod221-app](https://github.com/klpod221)** ecosystem, built alongside [Kerminal](https://github.com/klpod221/kerminal) and [KReq](https://github.com/klpod221/kreq) using the shared **[klpod221-kit](https://github.com/klpod221/klpod221-kit)** foundation (`klpod221-vault` and design tokens).

## ✨ Features & Roadmap

### Completed (Milestone 1 — Foundation)
- **Encrypted Credential Vault**: powered by `klpod221-vault` (AES-256-GCM + Argon2id) for IMAP/SMTP passwords and OAuth2 tokens
- **Local-First SQLite Storage (`WAL`) + `FTS5` Instant Search**: idempotent message upserts by `(folder_id, uid)` and synchronized full-text search across subject, sender, and body
- **3-Pane Flat UI**: resizable `AccountRail`, `FolderSidebar`, `MessageList`, `MessageReader`, and `StatusBar` with **Dark / Light** themes and **Amber** accent (`#f59e0b` dark / `#d97706` light)
- **Decoupled Vue 3 UI Primitives**: `KButton`, `KInput`, `KModal`, `KContextMenu`, `KTooltip`, and `KSplitPane` wrapping `reka-ui` cleanly inside `src/components/ui/`

### Upcoming Milestones
- **Milestone 2**: OAuth2 PKCE + loopback auth (Gmail & Outlook / Microsoft 365), IMAP sync (`UID`/`UIDVALIDITY` + `IDLE`), SMTP send with threading & `Sent` `APPEND`
- **Milestone 3**: `ammonia` HTML sanitizer + remote image blocking, sandboxed reader iframe, full Composer with attachments & draft auto-save, keyboard shortcuts
- **Milestone 4**: Settings, signatures, auto-update check, and GitHub Actions release pipeline (`tauri-release.yml`)

## 🧱 Architecture

- **`crates/kbox-core/`**: Pure Rust library (zero `tauri` / `gpui` dependencies, enforced by `cargo xtask ci`) — models, `CredentialVault`, `MailStore` (SQLite + FTS5)
- **`src-tauri/`**: Thin Tauri v2 shell exposing typed IPC commands (`accounts`, `mail`, `settings`)
- **`src/`**: Vue 3 + TypeScript + Pinia + Tailwind CSS v4 following a clean 3-layer flow (`Component → Store → API`)
- **`xtask/`**: Automated architecture boundary enforcement, workspace check, and test runner

## 🚀 Development

### Prerequisites
- **Rust** (latest stable, with `cargo`)
- **Node.js** & **npm**
- **Linux system libraries**: `webkit2gtk-4.1`, `gtk3`, `librsvg2`

### Commands

```bash
# Install frontend dependencies
npm install

# Run desktop app in development mode
npm run tauri dev

# Run architecture check, workspace check, and unit tests
cargo xtask ci

# Lint Rust workspace (zero warnings policy)
cargo clippy --workspace --all-targets -- -D warnings

# Type-check and build frontend
npm run typecheck && npm run build
```

## 📝 License

Licensed under the [GPL-3.0-or-later](LICENSE) license.

## 👤 Author

**Bùi Thanh Xuân (klpod221)** — [GitHub](https://github.com/klpod221)
