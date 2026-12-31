// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "../api/client";
import { useAccountsStore } from "../stores/accounts";
import { useMailStore } from "../stores/mail";
import { useUiStore } from "../stores/ui";

interface SyncProgress {
  stage: string;
  folder: string | null;
  current: number;
  total: number;
}

interface AccountSyncedPayload {
  account_id: string;
  messages_added: number;
}

interface OpenMessagePayload {
  account_id: string | null;
  folder_id: string | null;
  message_id: string | null;
}

export function installSyncEvents(): () => void {
  if (!isTauriRuntime()) {
    return () => {};
  }

  const uiStore = useUiStore();
  const accountsStore = useAccountsStore();
  const mailStore = useMailStore();
  let disposed = false;
  let unlistenProgress: UnlistenFn | null = null;
  let unlistenSynced: UnlistenFn | null = null;
  let unlistenOpenMessage: UnlistenFn | null = null;

  void listen<SyncProgress>("kbox:sync-progress", (event) => {
    const p = event.payload;
    if (p.total > 0 && p.folder) {
      uiStore.syncStatus = `Syncing ${p.folder} (${p.current}/${p.total})`;
    } else if (p.folder) {
      uiStore.syncStatus = `${p.stage} ${p.folder}...`;
    } else {
      uiStore.syncStatus = p.stage;
    }
  }).then((fn) => {
    if (disposed) fn();
    else unlistenProgress = fn;
  });

  void listen<AccountSyncedPayload>("kbox:account-synced", async (event) => {
    const { account_id, messages_added } = event.payload;
    if (account_id !== accountsStore.activeAccountId) return;
    await accountsStore.refreshFolders();
    if (messages_added > 0 || mailStore.messages.length === 0) {
      await mailStore.loadMessages();
    }
  }).then((fn) => {
    if (disposed) fn();
    else unlistenSynced = fn;
  });

  void listen<OpenMessagePayload>("kbox:open-message", async (event) => {
    const { account_id, folder_id, message_id } = event.payload;
    if (account_id && account_id !== accountsStore.activeAccountId) {
      await accountsStore.selectAccount(account_id);
    }
    await accountsStore.refreshFolders();
    if (folder_id) {
      accountsStore.activeFolderId = folder_id;
    }
    uiStore.searchQuery = "";
    uiStore.filterUnread = false;
    uiStore.filterStarred = false;
    uiStore.filterAttachments = false;
    await mailStore.loadMessages();
    if (message_id) {
      await mailStore.selectMessage(message_id);
    }
  }).then((fn) => {
    if (disposed) fn();
    else unlistenOpenMessage = fn;
  });

  return () => {
    disposed = true;
    unlistenProgress?.();
    unlistenSynced?.();
    unlistenOpenMessage?.();
  };
}
