// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import {
  isTauriRuntime,
  type Account,
  type AddImapAccountInput,
  type Contact,
  type Folder,
  type ProviderPreset,
  type StartOAuthAccountInput,
  type SyncOlderResult,
  type SyncReport,
} from "./client";

export async function listProviderPresets(): Promise<ProviderPreset[]> {
  if (!isTauriRuntime()) {
    return [
      {
        provider: "gmail",
        label: "Gmail",
        imap_host: "imap.gmail.com",
        imap_port: 993,
        imap_tls: true,
        smtp_host: "smtp.gmail.com",
        smtp_port: 465,
        smtp_tls: true,
        supports_oauth2: true,
        default_auth_kind: "oauth2_gmail",
      },
      {
        provider: "outlook",
        label: "Outlook / Microsoft 365",
        imap_host: "outlook.office365.com",
        imap_port: 993,
        imap_tls: true,
        smtp_host: "smtp.office365.com",
        smtp_port: 587,
        smtp_tls: false,
        supports_oauth2: true,
        default_auth_kind: "oauth2_outlook",
      },
      {
        provider: "custom",
        label: "Custom IMAP / SMTP",
        imap_host: "",
        imap_port: 993,
        imap_tls: true,
        smtp_host: "",
        smtp_port: 465,
        smtp_tls: true,
        supports_oauth2: false,
        default_auth_kind: "imap_password",
      },
    ];
  }
  return invoke<ProviderPreset[]>("list_provider_presets");
}

export async function listAccounts(): Promise<Account[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Account[]>("list_accounts");
}

export async function listFolders(accountId: string): Promise<Folder[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Folder[]>("list_folders", { accountId });
}

export async function testAccountConnection(input: AddImapAccountInput): Promise<number> {
  if (!isTauriRuntime()) {
    throw new Error("Connection test requires the KBox desktop app.");
  }
  return invoke<number>("test_account_connection", { input });
}

export async function addImapAccount(input: AddImapAccountInput): Promise<Account> {
  if (!isTauriRuntime()) {
    throw new Error("Adding accounts requires the KBox desktop app.");
  }
  return invoke<Account>("add_imap_account", { input });
}

export async function startOAuthAccount(input: StartOAuthAccountInput): Promise<Account> {
  if (!isTauriRuntime()) {
    throw new Error("OAuth2 sign-in requires the KBox desktop app.");
  }
  return invoke<Account>("start_oauth_account", { input });
}

export async function deleteAccount(accountId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("delete_account", { accountId });
}

export async function updateAccountSignature(
  accountId: string,
  signature: string,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("update_account_signature", { accountId, signature });
}

export async function updateAccountDisplayName(
  accountId: string,
  displayName: string,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("update_account_display_name", { accountId, displayName });
}

export async function updateAccountPassword(
  accountId: string,
  password: string,
): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("Updating password requires the KBox desktop app.");
  }
  await invoke("update_account_password", { accountId, password });
}

export async function syncAccount(accountId: string): Promise<SyncReport> {
  if (!isTauriRuntime()) {
    return { folders_synced: 0, messages_added: 0, new_notices: [] };
  }
  return invoke<SyncReport>("sync_account", { accountId });
}

export async function syncFolder(accountId: string, folderId: string): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("sync_folder", { accountId, folderId });
}

export async function syncOlderMessages(
  accountId: string,
  folderId: string,
  limit = 50,
): Promise<SyncOlderResult> {
  if (!isTauriRuntime()) return { added: 0, has_more: false };
  return invoke<SyncOlderResult>("sync_older_messages", { accountId, folderId, limit });
}

export async function searchContacts(query: string, limit = 10): Promise<Contact[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Contact[]>("search_contacts", { query, limit });
}
