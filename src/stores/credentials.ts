// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { ref } from "vue";
import {
  deleteOAuthApp,
  deleteSavedPassword,
  getVaultStatus,
  listOAuthApps,
  listSavedPasswords,
  saveOAuthApp as apiSaveOAuthApp,
  savePasswordEntry as apiSavePasswordEntry,
} from "../api/credentials";
import type {
  OAuthAppMeta,
  SaveOAuthAppInput,
  SavedPasswordMeta,
  SavePasswordInput,
  VaultStatus,
} from "../api/client";

export const useCredentialsStore = defineStore("credentials", () => {
  const vaultStatus = ref<VaultStatus | null>(null);
  const oauthApps = ref<OAuthAppMeta[]>([]);
  const savedPasswords = ref<SavedPasswordMeta[]>([]);
  const loadError = ref<string>("");

  async function loadAll() {
    loadError.value = "";
    try {
      const [status, apps, passwords] = await Promise.all([
        getVaultStatus(),
        listOAuthApps(),
        listSavedPasswords(),
      ]);
      vaultStatus.value = status;
      oauthApps.value = apps;
      savedPasswords.value = passwords;
    } catch (err) {
      loadError.value = err instanceof Error ? err.message : String(err);
    }
  }

  async function saveOAuthApp(input: SaveOAuthAppInput): Promise<OAuthAppMeta> {
    const saved = await apiSaveOAuthApp(input);
    await loadAll();
    return saved;
  }

  async function removeOAuthApp(id: string) {
    await deleteOAuthApp(id);
    await loadAll();
  }

  async function savePassword(input: SavePasswordInput): Promise<SavedPasswordMeta> {
    const saved = await apiSavePasswordEntry(input);
    await loadAll();
    return saved;
  }

  async function removePassword(id: string) {
    await deleteSavedPassword(id);
    await loadAll();
  }

  return {
    vaultStatus,
    oauthApps,
    savedPasswords,
    loadError,
    loadAll,
    saveOAuthApp,
    removeOAuthApp,
    savePassword,
    removePassword,
  };
});
