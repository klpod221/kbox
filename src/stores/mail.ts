// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { ref } from "vue";
import { syncOlderMessages } from "../api/accounts";
import {
  deleteMessages,
  fetchMessageBody,
  getMessage,
  listMessages,
  moveMessages,
  searchMessages,
  setMessageFlags,
} from "../api/mail";
import type { MessageDetail, MessageSummary } from "../api/client";
import { useAccountsStore } from "./accounts";
import { useUiStore } from "./ui";

export const useMailStore = defineStore("mail", () => {
  const messages = ref<MessageSummary[]>([]);
  const selectedMessageId = ref<string | null>(null);
  const selectedMessage = ref<MessageDetail | null>(null);
  const selectedIds = ref<string[]>([]);
  const loading = ref(false);
  const loadingOlder = ref(false);
  const hydratingBody = ref(false);
  const hasMoreOlder = ref(true);
  const pageLimit = ref(100);

  function resetSelection() {
    selectedMessageId.value = null;
    selectedMessage.value = null;
    selectedIds.value = [];
    pageLimit.value = 100;
  }

  async function loadMessages() {
    const accountsStore = useAccountsStore();
    const uiStore = useUiStore();
    const folderId = accountsStore.activeFolderId;

    loading.value = true;
    try {
      const hasSearch =
        uiStore.searchQuery.trim().length > 0 ||
        uiStore.filterUnread ||
        uiStore.filterStarred ||
        uiStore.filterAttachments;

      if (hasSearch) {
        messages.value = await searchMessages({
          text: uiStore.searchQuery.trim(),
          account_id: accountsStore.activeAccountId,
          folder_id: folderId,
          unread_only: uiStore.filterUnread,
          starred_only: uiStore.filterStarred,
          has_attachments: uiStore.filterAttachments,
          limit: 200,
          offset: 0,
        });
      } else if (folderId) {
        messages.value = await listMessages(folderId, pageLimit.value, 0);
      } else {
        messages.value = [];
      }
    } finally {
      loading.value = false;
    }
  }

  async function loadOlderMessages() {
    const accountsStore = useAccountsStore();
    const accountId = accountsStore.activeAccountId;
    const folderId = accountsStore.activeFolderId;
    if (!accountId || !folderId || loadingOlder.value) return;

    loadingOlder.value = true;
    try {
      // Instant local pagination when already-backfilled headers exist in SQLite.
      if (messages.value.length >= pageLimit.value) {
        pageLimit.value += 100;
        await loadMessages();
        return;
      }
      const result = await syncOlderMessages(accountId, folderId, 100);
      hasMoreOlder.value = result.has_more;
      if (result.added > 0) {
        pageLimit.value += 100;
      }
      await accountsStore.refreshFolders();
      await loadMessages();
    } finally {
      loadingOlder.value = false;
    }
  }

  async function selectMessage(messageId: string) {
    const accountsStore = useAccountsStore();
    selectedMessageId.value = messageId;
    const detail = await getMessage(messageId);
    selectedMessage.value = detail;

    // Auto mark-as-read when opening an unread message.
    if (detail && !detail.is_read) {
      detail.is_read = true;
      const row = messages.value.find((m) => m.id === messageId);
      if (row) row.is_read = true;
      await setMessageFlags([messageId], true, null);
      await accountsStore.refreshFolders();
    }

    // Hydrate body & attachments on demand for header-only messages.
    if (detail && !detail.body_loaded) {
      hydratingBody.value = true;
      try {
        const hydrated = await fetchMessageBody(messageId);
        if (selectedMessageId.value === messageId && hydrated) {
          hydrated.is_read = true;
          selectedMessage.value = hydrated;
          const row = messages.value.find((m) => m.id === messageId);
          if (row) {
            row.snippet = hydrated.snippet;
            row.has_attachments = hydrated.has_attachments;
          }
        }
      } finally {
        if (selectedMessageId.value === messageId) {
          hydratingBody.value = false;
        }
      }
    } else {
      hydratingBody.value = false;
    }
  }

  function toggleSelect(messageId: string) {
    const idx = selectedIds.value.indexOf(messageId);
    if (idx >= 0) {
      selectedIds.value.splice(idx, 1);
    } else {
      selectedIds.value.push(messageId);
    }
  }

  function clearSelection() {
    selectedIds.value = [];
  }

  async function selectNext() {
    if (messages.value.length === 0) return;
    const idx = messages.value.findIndex((m) => m.id === selectedMessageId.value);
    const next = messages.value[Math.min(messages.value.length - 1, idx + 1)];
    if (next) await selectMessage(next.id);
  }

  async function selectPrev() {
    if (messages.value.length === 0) return;
    const idx = messages.value.findIndex((m) => m.id === selectedMessageId.value);
    const prevIdx = idx <= 0 ? 0 : idx - 1;
    const prev = messages.value[prevIdx];
    if (prev) await selectMessage(prev.id);
  }

  async function toggleRead(message: MessageSummary) {
    const accountsStore = useAccountsStore();
    const next = !message.is_read;
    await setMessageFlags([message.id], next, null);
    message.is_read = next;
    if (selectedMessage.value?.id === message.id) {
      selectedMessage.value.is_read = next;
    }
    await accountsStore.refreshFolders();
  }

  async function toggleStar(message: MessageSummary) {
    const next = !message.is_starred;
    await setMessageFlags([message.id], null, next);
    message.is_starred = next;
    if (selectedMessage.value?.id === message.id) {
      selectedMessage.value.is_starred = next;
    }
  }

  async function deleteMessagesAction(ids: string[]) {
    if (ids.length === 0) return;
    const accountsStore = useAccountsStore();
    await deleteMessages(ids);
    if (selectedMessageId.value && ids.includes(selectedMessageId.value)) {
      selectedMessageId.value = null;
      selectedMessage.value = null;
    }
    selectedIds.value = selectedIds.value.filter((id) => !ids.includes(id));
    await accountsStore.refreshFolders();
    await loadMessages();
  }

  async function archiveMessagesAction(ids: string[]) {
    if (ids.length === 0) return;
    const accountsStore = useAccountsStore();
    const archive = accountsStore.folders.find((f) => f.role === "archive");
    if (!archive) return;
    await moveMessages(ids, archive.id);
    if (selectedMessageId.value && ids.includes(selectedMessageId.value)) {
      selectedMessageId.value = null;
      selectedMessage.value = null;
    }
    selectedIds.value = selectedIds.value.filter((id) => !ids.includes(id));
    await accountsStore.refreshFolders();
    await loadMessages();
  }

  return {
    messages,
    selectedMessageId,
    selectedMessage,
    selectedIds,
    loading,
    loadingOlder,
    hydratingBody,
    hasMoreOlder,
    resetSelection,
    loadMessages,
    loadOlderMessages,
    selectMessage,
    toggleSelect,
    clearSelection,
    selectNext,
    selectPrev,
    toggleRead,
    toggleStar,
    deleteMessagesAction,
    archiveMessagesAction,
  };
});
