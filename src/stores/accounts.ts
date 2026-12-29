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
  updateAccountDisplayName as apiUpdateAccountDisplayName,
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
import { useMailStore } from "./mail";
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

  async function refreshFolders() {
    const id = activeAccountId.value;
    if (!id) return;
    folders.value = await listFolders(id);
    if (!activeFolderId.value && folders.value.length > 0) {
      const inbox = folders.value.find((f) => f.role === "inbox") ?? folders.value[0];
      activeFolderId.value = inbox.id;
    }
  }

  async function selectAccount(accountId: string) {
    const mailStore = useMailStore();
    const uiStore = useUiStore();
    activeAccountId.value = accountId;
    mailStore.resetSelection();
    uiStore.drawerOpen = false;
    folders.value = await listFolders(accountId);
    const inbox = folders.value.find((f) => f.role === "inbox") ?? folders.value[0];
    activeFolderId.value = inbox ? inbox.id : null;
    if (folders.value.length === 0) {
      void syncActiveAccount();
    }
  }

  function selectFolder(folderId: string) {
    const mailStore = useMailStore();
    const uiStore = useUiStore();
    activeFolderId.value = folderId;
    mailStore.resetSelection();
    mailStore.hasMoreOlder = true;
    uiStore.drawerOpen = false;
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
    const mailStore = useMailStore();
    await apiDeleteAccount(accountId);
    if (activeAccountId.value === accountId) {
      activeAccountId.value = null;
      folders.value = [];
      activeFolderId.value = null;
      mailStore.resetSelection();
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

  async function saveDisplayName(accountId: string, displayName: string) {
    const trimmed = displayName.trim();
    if (!trimmed) return;
    await apiUpdateAccountDisplayName(accountId, trimmed);
    const target = accounts.value.find((a) => a.id === accountId);
    if (target) {
      target.display_name = trimmed;
    }
  }

  async function updatePassword(accountId: string, password: string) {
    await apiUpdateAccountPassword(accountId, password);
  }

  async function syncFolder(folderId: string) {
    const id = activeAccountId.value;
    if (!id) return;
    const uiStore = useUiStore();
    const mailStore = useMailStore();
    if (uiStore.syncing) return;

    uiStore.syncing = true;
    uiStore.syncError = "";
    uiStore.syncStatus = "Syncing folder...";
    try {
      const added = await apiSyncFolder(id, folderId);
      if (activeAccountId.value === id) {
        await refreshFolders();
        if (activeFolderId.value === folderId) {
          await mailStore.loadMessages();
        }
      }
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
    const mailStore = useMailStore();
    if (uiStore.syncing) return;

    uiStore.syncing = true;
    uiStore.syncError = "";
    uiStore.syncStatus = "Syncing...";
    try {
      const report = await apiSyncAccount(id);
      if (activeAccountId.value === id) {
        if (activeAccount.value && !activeAccount.value.avatar_url) {
          accounts.value = await listAccounts();
        }
        await refreshFolders();
        await mailStore.loadMessages();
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
    refreshFolders,
    selectAccount,
    selectFolder,
    addImapAccount,
    startOAuthAccount,
    deleteAccount,
    saveSignature,
    saveDisplayName,
    updatePassword,
    syncActiveAccount,
    syncFolder,
  };
});
