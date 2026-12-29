import { invoke } from "@tauri-apps/api/core";

export type AuthKind = "imap_password" | "oauth2_gmail" | "oauth2_outlook";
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
  created_at_unix: number;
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

export interface MessageDetail extends MessageSummary {
  to: EmailAddress[];
  cc: EmailAddress[];
  body_text: string;
  body_html: string | null;
  raw_size: number;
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
  sync_interval_secs: number;
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function listAccounts(): Promise<Account[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Account[]>("list_accounts");
}

export async function listFolders(accountId: string): Promise<Folder[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Folder[]>("list_folders", { accountId });
}

export async function listMessages(
  folderId: string,
  limit = 100,
  offset = 0,
): Promise<MessageSummary[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MessageSummary[]>("list_messages", { folderId, limit, offset });
}

export async function getMessage(messageId: string): Promise<MessageDetail | null> {
  if (!isTauriRuntime()) return null;
  return invoke<MessageDetail | null>("get_message", { messageId });
}

export async function searchMessages(query: SearchQuery): Promise<MessageSummary[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MessageSummary[]>("search_messages", { query });
}

export async function setMessageFlags(
  messageIds: string[],
  isRead: boolean | null,
  isStarred: boolean | null,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_message_flags", { messageIds, isRead, isStarred });
}

export async function getAppSettings(): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    return { theme: "dark", sync_interval_secs: 180 };
  }
  return invoke<AppSettings>("get_app_settings");
}

export async function saveAppSettings(settings: AppSettings): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("save_app_settings", { settings });
}
