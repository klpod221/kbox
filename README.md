<div align="center">
    <img src="assets/logo.svg" alt="KBox Logo" width="96" />
    <h1>KBox: Modern Local-First Desktop Mail Client</h1>
    <p>A fast, calm, local-first desktop mail client built with Tauri v2, Vue 3, and Rust — featuring multi-account IMAP/SMTP & OAuth2 PKCE, encrypted credential storage, SQLite FTS5 instant search, and safe HTML email rendering powered by <code>klpod221-kit</code>.</p>
    <img src="https://img.shields.io/github/last-commit/klpod221/kbox?style=for-the-badge&color=f59e0b&labelColor=111827" alt="Last Commit">
    <img src="https://img.shields.io/github/stars/klpod221/kbox?style=for-the-badge&color=facc15&labelColor=111827" alt="GitHub Stars">
    <img src="https://img.shields.io/github/repo-size/klpod221/kbox?style=for-the-badge&color=a78bfa&labelColor=111827" alt="Repo Size">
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

**KBox** is a modern, lightweight desktop mail client crafted with **Tauri v2**, **Vue 3**, and **Rust**, built on the shared **[klpod221-kit](https://github.com/klpod221/klpod221-kit)** ecosystem foundation. Designed alongside [Kerminal](https://github.com/klpod221/kerminal) and [KReq](https://github.com/klpod221/kreq), it combines a calm Flat UI aesthetic, instant local-first SQLite FTS5 search, encrypted credential storage, and safe HTML rendering—without Electron bloat.

## 🚀 Table Of Content

- [📝 Description](#-description)
- [🚀 Table Of Content](#-table-of-content)
- [✨ Features](#-features)
  - [📬 Multi-Account IMAP / SMTP \& OAuth2 PKCE](#-multi-account-imap--smtp--oauth2-pkce)
  - [🛡️ Safe HTML Reader \& Privacy](#️-safe-html-reader--privacy)
  - [🔍 Instant Local Search \& Productivity](#-instant-local-search--productivity)
  - [🔐 Encrypted Vault \& Unified Flat UI](#-encrypted-vault--unified-flat-ui)
- [⌨️ Keyboard Shortcuts](#️-keyboard-shortcuts)
- [📦 Installation](#-installation)
- [🚀 Development](#-development)
- [🤝 Contributing](#-contributing)
- [❗ Known Issues](#-known-issues)
- [📝 License](#-license)
- [👤 Author](#-author)
- [🙏 Acknowledgments](#-acknowledgments)
- [📮 Support](#-support)
- [⭐ Star History](#-star-history)

## ✨ Features

### 📬 Multi-Account IMAP / SMTP & OAuth2 PKCE
- **Quick provider presets**: **Gmail**, **Outlook / Microsoft 365**, **iCloud Mail**, **Fastmail**, **Zoho Mail**, **Proton Mail Bridge**, and **Custom IMAP / SMTP**
- **OAuth2 PKCE (S256)** with local loopback callback (`127.0.0.1`) and automatic token refresh for **Gmail** and **Outlook / Microsoft 365** (supports custom Client IDs in **Settings → OAuth**)
- **App Password / IMAP + SMTP** authentication with inline **Test Connection** before saving
- **Pure-Rust TLS** (`rustls` / `aws_lc_rs`) — no system OpenSSL dependency required, plus plain localhost support for Proton Mail Bridge
- **Real-time IMAP IDLE & OS notifications**: Push wake-up on `INBOX` with native desktop notifications (`tauri-plugin-notification`), configurable background sync, and live progress in the status bar
- **Header-only backfill & infinite scroll**: Lightweight header indexing with configurable **Sync window** and smooth scroll-to-load older messages
- **Real account avatars**: Automatic Google UserInfo / Microsoft Graph photo fetching (with Gravatar fallback and clean 2-character initials) cached locally as data URIs
- **SMTP send** with attachments, inline images, `In-Reply-To` / `References` threading headers, and automatic IMAP `APPEND` into `Sent`

### 🛡️ Safe HTML Reader & Privacy
- **`ammonia` HTML sanitizer** strips `<script>`, `<iframe>`, event handlers (`on*`), and unsafe `javascript:` URLs
- **Sandboxed `<iframe>` rendering** (`sandbox="allow-popups allow-popups-to-escape-sandbox"`) isolates untrusted email HTML from the desktop shell
- **Remote images blocked by default** with a per-message **Load images** toggle and a global policy in **Settings → General**, plus inline **`cid:`** image resolution
- **Dark Reader & Print**: Built-in reading-pane theme inversion toggle and one-click printing
- **Safe Attachment Download**: Native **Save As** dialog (`tauri-plugin-dialog`) with dangerous-file scanning (executable extensions, double extensions, Unicode RLO spoofing, macro-enabled docs, and PE/ELF/Mach-O/`#!` magic bytes) and a security warning modal

### 🔍 Instant Local Search & Productivity
- **Local-first SQLite (`WAL`) + `FTS5`** virtual table with automatic triggers for instant full-text search across subject, sender, and body
- Quick filter chips: **Unread**, **Starred**, and **Attachments**
- **Conversation Threading**: Groups related replies into expandable thread views
- **Multi-select & Context Menus**: `Ctrl/Cmd+Click` and `Shift+Click` bulk actions (`Mark as read/unread`, `Star`, `Archive`, `Delete`), plus folder context menus
- **Rich Composer & Inline Reply**: **TipTap** rich text editor (formatting, links, inline images), floating/expandable composer, **inline reply**, generic tag input with **SQLite Contacts autocomplete**, per-account signatures, and **Local Drafts** auto-save & resume
- **Email Templates & Auto Rules**: Reusable message templates and sender/subject rules applied automatically during sync
- **`.ics` Calendar Invites**: Built-in event card preview for calendar invitations
- **Snooze & Scheduled Send**: Snooze messages to resurface later and schedule emails for future delivery
- Keyboard-first navigation (`j`/`k`, `c`, `r`, `a`, `e`, `#`, `/`)

### 🔐 Encrypted Vault, Tray & Unified Flat UI
- Powered by **[klpod221-kit](https://github.com/klpod221/klpod221-kit)** (`klpod221-core`, `klpod221-vault`, `tokens/klpod221-theme.css`)
- **Encrypted Credential Vault (`klpod221-vault`)**: Manage named **OAuth2 Apps** and **Saved Passwords** in **Settings → Credentials**, encrypted at rest with **AES-256-GCM + Argon2id**
- **System Tray & Autostart**: Minimize to tray, **Start minimized to tray**, and optional **Autostart on login**
- Default **Amber** accent (`#f59e0b` dark / `#d97706` light) with **responsive 3-mode layout** and bottom-right toast notifications matching `klpod221-ui`
- Built-in **Update Checker** against GitHub Releases (**Settings → About**)

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `j` / `k` | Select next / previous message |
| `c` | Compose new message |
| `r` | Reply to selected message |
| `a` | Reply All to selected message |
| `e` | Archive selected message(s) |
| `#` | Delete selected message(s) |
| `/` | Focus search bar |
| `Esc` | Close active modal |

## 📦 Installation

### Arch Linux (AUR)
```bash
yay -S kbox-bin   # prebuilt binary (recommended)
yay -S kbox       # build from source
```

### Flatpak
Download `kbox-x86_64.flatpak` from [GitHub Releases](https://github.com/klpod221/kbox/releases) and install:
```bash
flatpak install --user kbox-x86_64.flatpak
```

### Other Platforms
Download the latest release for **Linux** (`.AppImage`, `.deb`, `.rpm`, `.tar.gz`, `.flatpak`), **macOS** (`aarch64` & `x86_64` `.dmg`), and **Windows** (`.exe`, `.msi`) from [GitHub Releases](https://github.com/klpod221/kbox/releases).

## 🚀 Development

### Prerequisites
- **Rust** (latest stable, with `cargo`)
- **Node.js** (20+) & **npm**
- **System libraries** (Linux): `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`, `pkg-config`

### Build & Run

```bash
git clone https://github.com/klpod221/kbox.git
cd kbox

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

### Project Structure

- **`crates/kbox-core`**: Pure Rust domain logic (presets, OAuth2 PKCE + loopback, IMAP client/parser/sync, SMTP builder/sender, `ammonia` HTML sanitizer, `CredentialVault`, and SQLite WAL + FTS5 storage) with zero `tauri` / `gpui` dependencies.
- **`src-tauri`**: Thin Tauri v2 desktop shell exposing typed IPC commands (`accounts`, `mail`, `compose`, `settings`), `.vault.key` bootstrap, and OAuth2 token auto-refresh.
- **`src`**: Vue 3 + TypeScript + Pinia + Tailwind CSS v4 frontend using a clean 3-layer flow (`Component → Store → API/<domain>.ts`) and decoupled `reka-ui` wrappers inside `src/components/ui/`.
- **`xtask`**: Developer tooling (`cargo xtask ci` enforces crate boundaries, checks, and tests).

### Key Technologies

| Layer | Technology | Purpose |
| --- | --- | --- |
| Desktop Shell | Tauri v2 | Native runtime, `tray-icon`, `tauri-plugin-dialog`, and `tauri-plugin-notification` |
| Frontend | Vue 3 + Vite + Pinia | Reactive 3-layer UI (`Component → Store → API`) |
| Rich Editor | TipTap | WYSIWYG email composer with formatting, links, and inline images |
| UI Primitives | Reka UI + Tailwind CSS v4 | Accessible headless primitives styled with Flat UI tokens |
| Ecosystem Kit | `klpod221-kit` | `klpod221-core`, `klpod221-vault`, `klpod221-theme.css` |
| Mail Protocols | `async-imap` + `lettre` + `mail-parser` | Pure-Rust IMAP sync, MIME parsing, and SMTP send |
| Security & TLS | `rustls` (`aws_lc_rs`) + `ammonia` | Modern TLS, OAuth2 PKCE, and HTML sanitization |
| Storage | SQLite (`rusqlite` bundled + `FTS5`) | Local-first persistence and instant full-text search |

## 🤝 Contributing

Contributions are welcome! Please follow these guidelines:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## ❗ Known Issues

- **Gmail OAuth2 restriction**: Google classifies the IMAP/SMTP scope (`https://mail.google.com/`) as a **Restricted scope**. Publishing a shared OAuth2 app for all users requires Google verification plus an annual **CASA Tier 2** security audit, so KBox does not bundle a public Gmail OAuth2 Client ID. You have two free ways to connect Gmail:
  - **Option 1 — Google App Password (Recommended & fastest)**:
    1. Turn on **2-Step Verification** in your [Google Account Security](https://myaccount.google.com/security) settings.
    2. Open [App Passwords](https://myaccount.google.com/apppasswords), create a new password (e.g., `KBox`), and copy the 16-character code.
    3. In KBox, click **`+`** → **Gmail** → switch to **App Password / IMAP**, enter your Gmail address and paste the App Password (without spaces), then click **Test Connection** → **Add Account**.
  - **Option 2 — Bring Your Own Gmail OAuth2 Client ID**:
    1. Create a free project in [Google Cloud Console](https://console.cloud.google.com/).
    2. Go to **APIs & Services → Library**, search for **Gmail API**, and click **Enable**.
    3. Open **Google Auth Platform → Overview** (formerly *OAuth consent screen*) and click **Get started** to complete the initial setup (App name, support email, **External** audience, contact email).
    4. Under **Google Auth Platform → Audience**, keep the publishing status in **Testing** mode (free, up to 100 test users) and click **+ Add users** to add your Gmail address.
    5. Under **Google Auth Platform → Data Access**, click **Add or remove scopes**, add `https://mail.google.com/`, and click **Save**.
    6. Under **Google Auth Platform → Clients**, click **+ Create client**, select **Desktop app**, and copy both the generated **Client ID** and **Client Secret** (Google requires the Client Secret even for Desktop PKCE).
    7. Paste both into KBox (**Add Account → Gmail → OAuth2**, and optionally save the Client ID in **Settings → OAuth**) and click **Sign in with Google**.
- **Outlook / Microsoft 365 OAuth2**: You can register a free Public/Desktop app in [Microsoft Entra ID](https://entra.microsoft.com/) with redirect URI `http://127.0.0.1` and delegated permissions `IMAP.AccessAsUser.All` and `SMTP.Send`, then paste the Application (Client) ID into **Settings → OAuth**.
- **macOS signing & notarization**: macOS builds are **not signed/notarized yet** due to Apple Developer Program fees (**99 USD/year**). You can build from source or clear the quarantine flag after installing: `xattr -rd com.apple.quarantine /Applications/KBox.app`.

## 📝 License

This project is licensed under the [GPL-3.0 License](https://www.gnu.org/licenses/gpl-3.0.html) - see the [LICENSE](LICENSE) file for details.

## 👤 Author

**Bùi Thanh Xuân (klpod221)**

- Website: [klpod221.com](https://klpod221.com)
- GitHub: [@klpod221](https://github.com/klpod221)
- Email: [klpod221@gmail.com](mailto:klpod221@gmail.com)

## 🙏 Acknowledgments

- **Tauri** - For the lightweight cross-platform desktop runtime
- **Vue 3** & **Reka UI** - For the reactive frontend and accessible headless primitives
- **klpod221-kit** - For the shared design tokens, core utils, and encrypted vault
- **`async-imap`**, **`lettre`**, & **`mail-parser`** - For pure-Rust email protocols and MIME handling
- **`ammonia`** - For safe HTML email sanitization
- **Lucide** - For the crisp icon set

## 📮 Support

If you encounter any issues or have questions:

1. Check existing [Issues](https://github.com/klpod221/kbox/issues)
2. Create a new issue with detailed information
3. Contact via email: klpod221@gmail.com

## ⭐ Star History

<a href="https://www.star-history.com/?repos=klpod221%2Fkbox&type=date&legend=bottom-right">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=klpod221/kbox&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=klpod221/kbox&type=date&legend=top-left" />
   <img alt="Star History Chart" src="https://api.star-history.com/chart?repos=klpod221/kbox&type=date&legend=top-left" />
 </picture>
</a>

---

<div align="center">
    <p>Made with ❤️ by klpod221</p>
    <p>⭐ Star this repository if you find it helpful!</p>
</div>
