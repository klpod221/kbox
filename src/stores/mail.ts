import { defineStore } from "pinia";
import { ref } from "vue";
import {
  getMessage,
  listMessages,
  searchMessages,
  setMessageFlags,
  type MessageDetail,
  type MessageSummary,
} from "../api/tauri";
import { useAccountsStore } from "./accounts";
import { useUiStore } from "./ui";

export const useMailStore = defineStore("mail", () => {
  const messages = ref<MessageSummary[]>([]);
  const selectedMessageId = ref<string | null>(null);
  const selectedMessage = ref<MessageDetail | null>(null);
  const loading = ref(false);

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
          limit: 100,
          offset: 0,
        });
      } else if (folderId) {
        messages.value = await listMessages(folderId, 100, 0);
      } else {
        messages.value = [];
      }
    } finally {
      loading.value = false;
    }
  }

  async function selectMessage(messageId: string) {
    selectedMessageId.value = messageId;
    selectedMessage.value = await getMessage(messageId);
  }

  async function toggleRead(message: MessageSummary) {
    const next = !message.is_read;
    await setMessageFlags([message.id], next, null);
    message.is_read = next;
    if (selectedMessage.value?.id === message.id) {
      selectedMessage.value.is_read = next;
    }
  }

  async function toggleStar(message: MessageSummary) {
    const next = !message.is_starred;
    await setMessageFlags([message.id], null, next);
    message.is_starred = next;
    if (selectedMessage.value?.id === message.id) {
      selectedMessage.value.is_starred = next;
    }
  }

  return {
    messages,
    selectedMessageId,
    selectedMessage,
    loading,
    loadMessages,
    selectMessage,
    toggleRead,
    toggleStar,
  };
});
