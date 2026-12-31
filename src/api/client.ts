// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

export type AuthKind = "imap_password" | "oauth2_gmail" | "oauth2_outlook";
export type OAuthProvider = "gmail" | "outlook";
export type AccountProvider =
  | "gmail"
  | "outlook"
  | "icloud"
  | "fastmail"
  | "zoho"
  | "proton_bridge"
  | "custom";
export type FolderRole =
  | "inbox"
  | "sent"
  | "drafts"
  | "archive"
  | "spam"
  | "trash"
  | "custom";

export interface ProviderPreset {
  provider: AccountProvider;
  label: string;
  imap_host: string;
  imap_port: number;
  imap_tls: boolean;
  smtp_host: string;
  smtp_port: number;
  smtp_tls: boolean;
  supports_oauth2: boolean;
  default_auth_kind: AuthKind;
}

export interface Account {
  id: string;
  email: string;
  display_name: string;
  provider: AccountProvider;
  auth_kind: AuthKind;
  imap_host: string;
  imap_port: number;
  imap_tls: boolean;
  smtp_host: string;
  smtp_port: number;
  smtp_tls: boolean;
  signature: string;
  oauth_app_id: string | null;
  password_id: string | null;
  avatar_url: string | null;
  created_at_unix: number;
}

export interface AddImapAccountInput {
  email: string;
  display_name: string;
  provider: AccountProvider;
  imap_host: string;
  imap_port: number;
  imap_tls: boolean;
  smtp_host: string;
  smtp_port: number;
  smtp_tls: boolean;
  password: string;
  password_id?: string | null;
  save_password_as?: string | null;
}

export interface StartOAuthAccountInput {
  email: string;
  display_name: string;
  provider: OAuthProvider;
  oauth_app_id?: string | null;
  client_id: string;
  client_secret?: string;
  save_app_name?: string | null;
}

export interface SyncReport {
  folders_synced: number;
  messages_added: number;
  new_notices: {
    message_id: string;
    folder_id: string;
    from_name: string;
    from_addr: string;
    subject: string;
  }[];
}

export interface SyncOlderResult {
  added: number;
  has_more: boolean;
}

export interface Contact {
  email: string;
  name: string;
  use_count: number;
  last_used_unix: number;
}

export interface Folder {
  id: string;
  account_id: string;
  remote_name: string;
  display_name: string;
  role: FolderRole;
  uid_validity: number;
  unread_count: number;
  total_count: number;
}

export interface EmailAddress {
  name: string;
  address: string;
}

export type RiskLevel = "safe" | "warning" | "danger";

export interface AttachmentRisk {
  level: RiskLevel;
  reasons: string[];
}

export interface DownloadAttachmentResult {
  status: "saved" | "cancelled" | "danger_blocked";
  saved_path: string | null;
  risk: AttachmentRisk;
}

export interface AttachmentMeta {
  id: string;
  message_id: string;
  filename: string;
  content_type: string;
  size_bytes: number;
  content_id: string | null;
}

export interface MessageSummary {
  id: string;
  account_id: string;
  folder_id: string;
  uid: number;
  message_id_header: string;
  thread_id: string;
  subject: string;
  from_name: string;
  from_addr: string;
  date_unix: number;
  snippet: string;
  is_read: boolean;
  is_starred: boolean;
  has_attachments: boolean;
}

export interface CalendarInvite {
  summary: string;
  start: string;
  end: string;
  location: string;
  organizer: string;
  description: string;
}

export interface EmailTemplate {
  id: string;
  name: string;
  subject: string;
  body_html: string;
  body_text: string;
  updated_at_unix: number;
}

export interface MailRule {
  id: string;
  name: string;
  enabled: boolean;
  match_field: "from" | "subject" | "any";
  match_value: string;
  action_kind: "mark_read" | "star" | "move_archive" | "move_trash";
  created_at_unix: number;
}

export interface ScheduledEmail {
  id: string;
  account_id: string;
  email_json: string;
  send_at_unix: number;
  created_at_unix: number;
}

export interface MessageDetail extends MessageSummary {
  to: EmailAddress[];
  cc: EmailAddress[];
  body_text: string;
  body_html: string | null;
  raw_size: number;
  body_loaded: boolean;
  calendar: CalendarInvite | null;
  attachments: AttachmentMeta[];
}

export interface SearchQuery {
  text: string;
  account_id: string | null;
  folder_id: string | null;
  unread_only: boolean;
  starred_only: boolean;
  has_attachments: boolean;
  limit: number;
  offset: number;
}

export interface AppSettings {
  theme: "dark" | "light";
  accent_hex: string;
  sync_interval_secs: number;
  sync_window_days: number;
  remote_images_policy: "block" | "allow";
  close_to_tray: boolean;
  notifications_enabled: boolean;
  conversation_view: boolean;
  launch_at_startup: boolean;
  start_minimized: boolean;
  gmail_client_id: string;
  gmail_client_secret: string;
  outlook_client_id: string;
  outlook_client_secret: string;
}

export type VaultBackend = "os_keychain" | "local_keyfile";

export interface VaultStatus {
  backend: VaultBackend;
  oauth_app_count: number;
  saved_password_count: number;
  account_secret_count: number;
}

export interface OAuthAppMeta {
  id: string;
  name: string;
  provider: OAuthProvider;
  client_id: string;
  has_secret: boolean;
  usage_count: number;
  created_at_unix: number;
  updated_at_unix: number;
}

export interface SaveOAuthAppInput {
  id?: string | null;
  name: string;
  provider: OAuthProvider;
  client_id: string;
  client_secret?: string | null;
}

export interface SavedPasswordMeta {
  id: string;
  name: string;
  username_hint: string;
  provider: AccountProvider;
  usage_count: number;
  created_at_unix: number;
  updated_at_unix: number;
}

export interface SavePasswordInput {
  id?: string | null;
  name: string;
  username_hint: string;
  provider: AccountProvider;
  password?: string | null;
}

export interface UpdateInfo {
  available: boolean;
  currentVersion: string;
  latestVersion: string;
  releaseUrl: string;
  notes: string | null;
  pubDate: string | null;
}

export interface SanitizedHtml {
  html: string;
  has_remote_images: boolean;
}

export interface Draft {
  id: string;
  account_id: string;
  to: string[];
  cc: string[];
  bcc: string[];
  subject: string;
  body_text: string;
  body_html: string | null;
  in_reply_to: string | null;
  references: string | null;
  updated_at_unix: number;
}

export interface OutgoingAttachment {
  filename: string;
  content_type: string;
  data: number[];
}

export interface OutgoingEmail {
  to: string[];
  cc: string[];
  bcc: string[];
  subject: string;
  body_text: string;
  body_html: string | null;
  in_reply_to: string | null;
  references: string | null;
  attachments: OutgoingAttachment[];
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}
