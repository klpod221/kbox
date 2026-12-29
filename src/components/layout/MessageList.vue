<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { Loader2, Mail, Menu, Paperclip, Search, Star } from "lucide-vue-next";
import { useViewport } from "../../composables/useViewport";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import type { MessageSummary } from "../../api/client";
import KContextMenu, { type KContextMenuItemDef } from "../ui/KContextMenu.vue";
import KInput from "../ui/KInput.vue";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();
const { mode } = useViewport();

const scrollContainerRef = ref<HTMLElement | null>(null);
const sentinelRef = ref<HTMLElement | null>(null);
let observer: IntersectionObserver | null = null;

function setupObserver() {
  observer?.disconnect();
  if (!sentinelRef.value || !scrollContainerRef.value) return;
  observer = new IntersectionObserver(
    (entries) => {
      if (
        entries.some((e) => e.isIntersecting) &&
        !hasSearchFilter.value &&
        mailStore.hasMoreOlder &&
        !mailStore.loadingOlder &&
        !mailStore.loading
      ) {
        void mailStore.loadOlderMessages();
      }
    },
    {
      root: scrollContainerRef.value,
      rootMargin: "240px",
    },
  );
  observer.observe(sentinelRef.value);
}

onMounted(() => setupObserver());
onBeforeUnmount(() => observer?.disconnect());
watch([sentinelRef, scrollContainerRef], () => setupObserver());

const hasSearchFilter = computed(
  () =>
    uiStore.searchQuery.trim().length > 0 ||
    uiStore.filterUnread ||
    uiStore.filterStarred ||
    uiStore.filterAttachments,
);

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

function targetIdsFor(msg: MessageSummary): string[] {
  if (mailStore.selectedIds.includes(msg.id)) {
    return [...mailStore.selectedIds];
  }
  return [msg.id];
}

function menuItemsFor(msg: MessageSummary): KContextMenuItemDef[] {
  const count = targetIdsFor(msg).length;
  const suffix = count > 1 ? ` (${count})` : "";
  return [
    { id: "toggle_read", label: msg.is_read ? "Mark as unread" : "Mark as read" },
    { id: "toggle_star", label: msg.is_starred ? "Remove star" : "Add star" },
    { id: "archive", label: `Archive${suffix}`, separatorBefore: true },
    { id: "delete", label: `Delete${suffix}`, danger: true },
  ];
}

function onRowClick(event: MouseEvent, msg: MessageSummary) {
  if (event.ctrlKey || event.metaKey) {
    mailStore.toggleSelect(msg.id);
    return;
  }
  mailStore.clearSelection();
  void mailStore.selectMessage(msg.id);
}

async function onContextSelect(actionId: string, msg: MessageSummary) {
  const ids = targetIdsFor(msg);
  if (actionId === "toggle_read") {
    await mailStore.toggleRead(msg);
  } else if (actionId === "toggle_star") {
    await mailStore.toggleStar(msg);
  } else if (actionId === "archive") {
    await mailStore.archiveMessagesAction(ids);
  } else if (actionId === "delete") {
    await mailStore.deleteMessagesAction(ids);
  }
}
</script>

<template>
  <section class="h-full flex flex-col bg-[var(--k-bg-primary)]">
    <div class="p-3 border-b border-[var(--k-border-subtle)] flex flex-col gap-2">
      <div class="flex items-center gap-2">
        <button
          v-if="mode !== 'wide'"
          type="button"
          class="w-[var(--k-control-md)] h-[var(--k-control-md)] shrink-0 inline-flex items-center justify-center rounded-[var(--k-radius-md)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[var(--k-text-secondary)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
          title="Open folders"
          @click="uiStore.drawerOpen = true"
        >
          <Menu class="w-4 h-4" />
        </button>
        <div class="flex-1 min-w-0">
          <KInput
            v-model="uiStore.searchQuery"
            input-id="kbox-search-input"
            placeholder="Search messages..."
          >
            <template #prefix>
              <Search class="w-4 h-4 text-[var(--k-text-dim)] shrink-0" />
            </template>
          </KInput>
        </div>
      </div>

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

    <div ref="scrollContainerRef" class="flex-1 overflow-y-auto">
      <template v-if="mailStore.messages.length > 0">
        <KContextMenu
          v-for="msg in mailStore.messages"
          :key="msg.id"
          :items="menuItemsFor(msg)"
          @select="onContextSelect($event, msg)"
        >
          <div
            class="px-3 py-2.5 border-b border-[var(--k-border-subtle)] cursor-pointer transition-colors flex flex-col gap-1 select-none"
            :class="
              mailStore.selectedMessageId === msg.id || mailStore.selectedIds.includes(msg.id)
                ? 'bg-[var(--k-accent-bg)]'
                : 'hover:bg-[var(--k-surface-hover)]'
            "
            @click="onRowClick($event, msg)"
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

        <div
          v-if="!hasSearchFilter && accountsStore.activeFolderId"
          ref="sentinelRef"
          class="px-3 py-3 flex items-center justify-center gap-2 text-[11px] text-[var(--k-text-dim)]"
        >
          <template v-if="mailStore.loadingOlder">
            <Loader2 class="w-3.5 h-3.5 animate-spin text-[var(--k-accent)]" />
            <span>Loading older messages...</span>
          </template>
          <span v-else-if="!mailStore.hasMoreOlder">End of folder</span>
        </div>
      </template>

      <div
        v-else
        class="h-full flex flex-col items-center justify-center p-6 text-center text-[var(--k-text-dim)] gap-2"
      >
        <Loader2 v-if="uiStore.syncing || mailStore.loading" class="w-6 h-6 animate-spin text-[var(--k-accent)]" />
        <Mail v-else class="w-8 h-8 opacity-50" />
        <p class="text-[13px] m-0">
          {{
            uiStore.syncing
              ? "Syncing folder..."
              : mailStore.loading
                ? "Loading messages..."
                : "No messages to show"
          }}
        </p>
      </div>
    </div>
  </section>
</template>
