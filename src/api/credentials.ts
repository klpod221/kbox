// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import {
  isTauriRuntime,
  type OAuthAppMeta,
  type SaveOAuthAppInput,
  type SavedPasswordMeta,
  type SavePasswordInput,
  type VaultStatus,
} from "./client";

export async function getVaultStatus(): Promise<VaultStatus> {
  if (!isTauriRuntime()) {
    return {
      backend: "local_keyfile",
      oauth_app_count: 0,
      saved_password_count: 0,
      account_secret_count: 0,
    };
  }
  return invoke<VaultStatus>("get_vault_status");
}

export async function listOAuthApps(): Promise<OAuthAppMeta[]> {
  if (!isTauriRuntime()) return [];
  return invoke<OAuthAppMeta[]>("list_oauth_apps");
}

export async function saveOAuthApp(input: SaveOAuthAppInput): Promise<OAuthAppMeta> {
  if (!isTauriRuntime()) {
    throw new Error("Saving OAuth apps requires the KBox desktop app.");
  }
  return invoke<OAuthAppMeta>("save_oauth_app", { input });
}

export async function deleteOAuthApp(id: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("delete_oauth_app", { id });
}

export async function listSavedPasswords(): Promise<SavedPasswordMeta[]> {
  if (!isTauriRuntime()) return [];
  return invoke<SavedPasswordMeta[]>("list_saved_passwords");
}

export async function savePasswordEntry(
  input: SavePasswordInput,
): Promise<SavedPasswordMeta> {
  if (!isTauriRuntime()) {
    throw new Error("Saving passwords requires the KBox desktop app.");
  }
  return invoke<SavedPasswordMeta>("save_password_entry", { input });
}

export async function deleteSavedPassword(id: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("delete_saved_password", { id });
}
