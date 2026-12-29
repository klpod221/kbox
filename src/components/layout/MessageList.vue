<script setup lang="ts">
import { watch } from "vue";
import { Mail, Paperclip, Search, Star } from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import type { MessageSummary } from "../../api/tauri";
import KContextMenu, { type KContextMenuItemDef } from "../ui/KContextMenu.vue";
import KInput from "../ui/KInput.vue";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

watch(
  [
    () => accountsStore.activeFolderId,
    () => uiStore.searchQuery,
    () => uiStore.filterUnread,
    () => uiStore.filterStarred,
    () => uiStore.filterAttachments,
  ],
  () => {
    void mailStore.loadMessages();
  },
  { immediate: true },
);

function formatDate(unix: number): string {
  const date = new Date(unix * 1000);
  const now = new Date();
  if (date.toDateString() === now.toDateString()) {
    return date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  }
  return date.toLocaleDateString([], { month: "short", day: "numeric" });
}

function menuItemsFor(msg: MessageSummary): KContextMenuItemDef[] {
  return [
    { id: "toggle_read", label: msg.is_read ? "Mark as unread" : "Mark as read" },
    { id: "toggle_star", label: msg.is_starred ? "Remove star" : "Add star" },
  ];
}

async function onContextSelect(actionId: string, msg: MessageSummary) {
  if (actionId === "toggle_read") {
    await mailStore.toggleRead(msg);
  } else if (actionId === "toggle_star") {
    await mailStore.toggleStar(msg);
  }
}
</script>

<template>
  <section class="h-full flex flex-col bg-[var(--k-bg-primary)]">
    <div class="p-3 border-b border-[var(--k-border-subtle)] flex flex-col gap-2">
      <KInput v-model="uiStore.searchQuery" placeholder="Search messages (FTS5)...">
        <template #prefix>
          <Search class="w-4 h-4 text-[var(--k-text-dim)] shrink-0" />
        </template>
      </KInput>

      <div class="flex items-center gap-1.5 flex-wrap">
        <button
          type="button"
          class="px-2 py-0.5 text-[11px] rounded-[var(--k-radius-sm)] border cursor-pointer transition-colors"
          :class="
            uiStore.filterUnread
              ? 'bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-text-primary)]'
              : 'bg-transparent border-[var(--k-border-subtle)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)]'
          "
          @click="uiStore.filterUnread = !uiStore.filterUnread"
        >
          Unread
        </button>
        <button
          type="button"
          class="px-2 py-0.5 text-[11px] rounded-[var(--k-radius-sm)] border cursor-pointer transition-colors"
          :class="
            uiStore.filterStarred
              ? 'bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-text-primary)]'
              : 'bg-transparent border-[var(--k-border-subtle)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)]'
          "
          @click="uiStore.filterStarred = !uiStore.filterStarred"
        >
          Starred
        </button>
        <button
          type="button"
          class="px-2 py-0.5 text-[11px] rounded-[var(--k-radius-sm)] border cursor-pointer transition-colors"
          :class="
            uiStore.filterAttachments
              ? 'bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-text-primary)]'
              : 'bg-transparent border-[var(--k-border-subtle)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)]'
          "
          @click="uiStore.filterAttachments = !uiStore.filterAttachments"
        >
          Attachments
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-y-auto">
      <template v-if="mailStore.messages.length > 0">
        <KContextMenu
          v-for="msg in mailStore.messages"
          :key="msg.id"
          :items="menuItemsFor(msg)"
          @select="onContextSelect($event, msg)"
        >
          <div
            class="px-3 py-2.5 border-b border-[var(--k-border-subtle)] cursor-pointer transition-colors flex flex-col gap-1"
            :class="
              mailStore.selectedMessageId === msg.id
                ? 'bg-[var(--k-accent-bg)]'
                : 'hover:bg-[var(--k-surface-hover)]'
            "
            @click="mailStore.selectMessage(msg.id)"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5 min-w-0">
                <span
                  v-if="!msg.is_read"
                  class="w-2 h-2 rounded-full bg-[var(--k-accent)] shrink-0"
                />
                <span
                  class="text-[13px] truncate"
                  :class="msg.is_read ? 'text-[var(--k-text-secondary)]' : 'font-semibold text-[var(--k-text-primary)]'"
                >
                  {{ msg.from_name || msg.from_addr }}
                </span>
              </div>
              <span class="text-[11px] text-[var(--k-text-dim)] shrink-0">
                {{ formatDate(msg.date_unix) }}
              </span>
            </div>

            <div class="flex items-center justify-between gap-2">
              <span
                class="text-[12px] truncate"
                :class="msg.is_read ? 'text-[var(--k-text-secondary)]' : 'font-medium text-[var(--k-text-primary)]'"
              >
                {{ msg.subject || "(No subject)" }}
              </span>
              <div class="flex items-center gap-1 shrink-0">
                <Paperclip
                  v-if="msg.has_attachments"
                  class="w-3.5 h-3.5 text-[var(--k-text-dim)]"
                />
                <button
                  type="button"
                  class="cursor-pointer p-0.5"
                  @click.stop="mailStore.toggleStar(msg)"
                >
                  <Star
                    class="w-3.5 h-3.5"
                    :class="
                      msg.is_starred
                        ? 'fill-[var(--k-accent)] text-[var(--k-accent)]'
                        : 'text-[var(--k-text-dim)] hover:text-[var(--k-text-secondary)]'
                    "
                  />
                </button>
              </div>
            </div>

            <p class="text-[12px] text-[var(--k-text-muted)] line-clamp-1 m-0">
              {{ msg.snippet }}
            </p>
          </div>
        </KContextMenu>
      </template>

      <div
        v-else
        class="h-full flex flex-col items-center justify-center p-6 text-center text-[var(--k-text-dim)] gap-2"
      >
        <Mail class="w-8 h-8 opacity-50" />
        <p class="text-[13px] m-0">
          {{ mailStore.loading ? "Loading messages..." : "No messages to show" }}
        </p>
      </div>
    </div>
  </section>
</template>
