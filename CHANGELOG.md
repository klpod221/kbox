# Changelog

All notable changes to **KBox** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Milestone 1 — Foundation**:
  - Rust workspace (`crates/kbox-core`, `src-tauri`, `xtask`) using Rust 2018+ module layout.
  - `kbox-core`: core domain models (`Account`, `Folder`, `MessageSummary`, `MessageDetail`, `AttachmentMeta`, `Draft`, `SearchQuery`), `CredentialVault` wrapper over `klpod221-vault` (AES-256-GCM + Argon2id), and `MailStore` (SQLite WAL + `FTS5` virtual table with sync triggers) plus unit tests.
  - `xtask`: architecture boundary check ensuring `kbox-core` never depends on `tauri` or `gpui`.
  - Thin Tauri v2 shell (`com.klpod221.KBox`) with `accounts`, `mail`, and `settings` IPC commands and generated brand icons.
  - Vue 3 + Vite + TypeScript + Pinia + Tailwind CSS v4 frontend with Flat UI **Dark / Light** theming and **Amber** accent (`#f59e0b` / `#d97706`) based on `klpod221-theme.css`.
  - Decoupled reusable UI primitives in `src/components/ui/` wrapping `reka-ui` (`KButton`, `KInput`, `KModal`, `KContextMenu`, `KTooltip`, `KSplitPane`).
  - 3-pane desktop mail layout (`AccountRail`, `FolderSidebar`, `MessageList`, `MessageReader`, `StatusBar`).
  - `LICENSE` (GPL-3.0-or-later), `README.md`, and `CHANGELOG.md`.
