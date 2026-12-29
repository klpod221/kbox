// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { computed, ref } from "vue";
import {
  addImapAccount as apiAddImapAccount,
  deleteAccount as apiDeleteAccount,
  listAccounts,
  listFolders,
  listProviderPresets,
  startOAuthAccount as apiStartOAuthAccount,
  syncAccount as apiSyncAccount,
  syncFolder as apiSyncFolder,
  updateAccountPassword as apiUpdateAccountPassword,
  updateAccountSignature as apiUpdateAccountSignature,
} from "../api/accounts";
import type {
  Account,
  AddImapAccountInput,
  Folder,
  ProviderPreset,
  StartOAuthAccountInput,
} from "../api/client";
import { useUiStore } from "./ui";

export const useAccountsStore = defineStore("accounts", () => {
  const presets = ref<ProviderPreset[]>([]);
  const accounts = ref<Account[]>([]);
  const activeAccountId = ref<string | null>(null);
  const folders = ref<Folder[]>([]);
  const activeFolderId = ref<string | null>(null);

  const activeAccount = computed(
    () => accounts.value.find((a) => a.id === activeAccountId.value) ?? null,
  );
  const activeFolder = computed(
    () => folders.value.find((f) => f.id === activeFolderId.value) ?? null,
  );

  async function loadPresets() {
    presets.value = await listProviderPresets();
  }

  async function loadAccounts() {
    accounts.value = await listAccounts();
    if (!activeAccountId.value && accounts.value.length > 0) {
      await selectAccount(accounts.value[0].id);
    }
  }

  async function selectAccount(accountId: string) {
    activeAccountId.value = accountId;
    folders.value = await listFolders(accountId);
    const inbox = folders.value.find((f) => f.role === "inbox") ?? folders.value[0];
    activeFolderId.value = inbox ? inbox.id : null;
  }

  function selectFolder(folderId: string) {
    activeFolderId.value = folderId;
    const folder = folders.value.find((f) => f.id === folderId);
    if (folder && folder.total_count === 0) {
      void syncFolder(folderId);
    }
  }

  async function addImapAccount(input: AddImapAccountInput): Promise<Account> {
    const account = await apiAddImapAccount(input);
    await loadAccounts();
    await selectAccount(account.id);
    return account;
  }

  async function startOAuthAccount(input: StartOAuthAccountInput): Promise<Account> {
    const account = await apiStartOAuthAccount(input);
    await loadAccounts();
    await selectAccount(account.id);
    return account;
  }

  async function deleteAccount(accountId: string) {
    await apiDeleteAccount(accountId);
    if (activeAccountId.value === accountId) {
      activeAccountId.value = null;
      folders.value = [];
      activeFolderId.value = null;
    }
    await loadAccounts();
  }

  async function saveSignature(accountId: string, signature: string) {
    await apiUpdateAccountSignature(accountId, signature);
    const target = accounts.value.find((a) => a.id === accountId);
    if (target) {
      target.signature = signature;
    }
  }

  async function updatePassword(accountId: string, password: string) {
    await apiUpdateAccountPassword(accountId, password);
  }

  async function syncFolder(folderId: string) {
    const id = activeAccountId.value;
    if (!id) return;
    const uiStore = useUiStore();
    uiStore.syncing = true;
    uiStore.syncError = "";
    uiStore.syncStatus = "Syncing folder...";
    try {
      const added = await apiSyncFolder(id, folderId);
      folders.value = await listFolders(id);
      uiStore.syncStatus = `Synced (${added} new)`;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      uiStore.syncError = msg;
      uiStore.syncStatus = "Sync failed";
    } finally {
      uiStore.syncing = false;
    }
  }

  async function syncActiveAccount() {
    const id = activeAccountId.value;
    if (!id) return;
    const uiStore = useUiStore();
    uiStore.syncing = true;
    uiStore.syncError = "";
    uiStore.syncStatus = "Syncing...";
    try {
      const report = await apiSyncAccount(id);
      folders.value = await listFolders(id);
      if (!activeFolderId.value && folders.value.length > 0) {
        const inbox = folders.value.find((f) => f.role === "inbox") ?? folders.value[0];
        activeFolderId.value = inbox.id;
      }
      uiStore.syncStatus = `Synced (${report.messages_added} new)`;
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      uiStore.syncError = msg;
      uiStore.syncStatus = "Sync failed";
    } finally {
      uiStore.syncing = false;
    }
  }

  return {
    presets,
    accounts,
    activeAccountId,
    activeAccount,
    folders,
    activeFolderId,
    activeFolder,
    loadPresets,
    loadAccounts,
    selectAccount,
    selectFolder,
    addImapAccount,
    startOAuthAccount,
    deleteAccount,
    saveSignature,
    updatePassword,
    syncActiveAccount,
    syncFolder,
  };
});
