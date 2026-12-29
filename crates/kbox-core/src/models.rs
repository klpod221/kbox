// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

pub mod account;
pub mod automation;
pub mod contact;
pub mod credential;
pub mod draft;
pub mod folder;
pub mod message;

pub use account::{Account, AccountProvider, AccountSecret, AuthKind};
pub use automation::{EmailTemplate, MailRule, ScheduledEmail, SnoozedMessage};
pub use contact::Contact;
pub use credential::{OAuthAppMeta, SavedPasswordMeta, VaultStatus};
pub use draft::Draft;
pub use folder::{Folder, FolderRole};
pub use message::{AttachmentMeta, EmailAddress, MessageDetail, MessageSummary, SearchQuery};
