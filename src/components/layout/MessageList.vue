<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { snoozeMessage } from "../../api/automation";
import {
  Archive,
  CheckCheck,
  Loader2,
  Mail,
  MailOpen,
  Menu,
  Paperclip,
  Search,
  Star,
  Trash2,
  X,
} from "lucide-vue-next";
import { useViewport } from "../../composables/useViewport";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import type { Draft, MessageSummary } from "../../api/client";
import KBadge from "../ui/KBadge.vue";
import KContextMenu, { type KContextMenuItemDef } from "../ui/KContextMenu.vue";
import KInput from "../ui/KInput.vue";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();
const { mode } = useViewport();

const lastClickedIndex = ref<number | null>(null);
const isDraftsFolder = computed(() => accountsStore.activeFolder?.role === "drafts");

interface DisplayRow {
  msg: MessageSummary;
  threadCount: number;
  hasUnread: boolean;
}

const displayRows = computed<DisplayRow[]>(() => {
  if (!uiStore.conversationView || hasSearchFilter.value) {
    return mailStore.messages.map((m) => ({
      msg: m,
      threadCount: 1,
      hasUnread: !m.is_read,
    }));
  }
  const map = new Map<string, DisplayRow>();
  const ordered: DisplayRow[] = [];
  for (const m of mailStore.messages) {
    const key = m.thread_id || m.id;
    const existing = map.get(key);
    if (existing) {
      existing.threadCount += 1;
      if (!m.is_read) existing.hasUnread = true;
    } else {
      const row: DisplayRow = { msg: m, threadCount: 1, hasUnread: !m.is_read };
      map.set(key, row);
      ordered.push(row);
    }
  }
  return ordered;
});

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
    if (isDraftsFolder.value) {
      void mailStore.loadDrafts();
    }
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
    { id: "snooze_3h", label: "Snooze 3 hours", separatorBefore: true },
    { id: "snooze_tomorrow", label: "Snooze until tomorrow" },
    { id: "archive", label: `Archive${suffix}`, separatorBefore: true },
    { id: "delete", label: `Delete${suffix}`, danger: true },
  ];
}

function onRowClick(event: MouseEvent, msg: MessageSummary, index: number) {
  if (event.shiftKey && lastClickedIndex.value !== null) {
    mailStore.selectRange(lastClickedIndex.value, index);
    return;
  }
  if (event.ctrlKey || event.metaKey) {
    mailStore.toggleSelect(msg.id);
    lastClickedIndex.value = index;
    return;
  }
  lastClickedIndex.value = index;
  mailStore.clearSelection();
  void mailStore.selectMessage(msg.id);
}

function openDraft(draft: Draft) {
  uiStore.openCompose({ kind: "draft", draft });
}

async function onBulkRead(isRead: boolean) {
  const ids = [...mailStore.selectedIds];
  await mailStore.bulkSetFlags(ids, isRead, null);
  uiStore.showToast(
    `Marked ${ids.length} message${ids.length === 1 ? "" : "s"} as ${isRead ? "read" : "unread"}`,
  );
  mailStore.clearSelection();
}

async function onBulkArchive() {
  const ids = [...mailStore.selectedIds];
  await mailStore.archiveMessagesAction(ids);
  uiStore.showToast(`Archived ${ids.length} message${ids.length === 1 ? "" : "s"}`);
}

async function onBulkDelete() {
  const ids = [...mailStore.selectedIds];
  await mailStore.deleteMessagesAction(ids);
  uiStore.showToast(`Deleted ${ids.length} message${ids.length === 1 ? "" : "s"}`);
}

async function onContextSelect(actionId: string, msg: MessageSummary) {
  const ids = targetIdsFor(msg);
  if (actionId === "toggle_read") {
    await mailStore.toggleRead(msg);
  } else if (actionId === "toggle_star") {
    await mailStore.toggleStar(msg);
  } else if (actionId === "snooze_3h") {
    const wake = Math.floor(Date.now() / 1000) + 3 * 3600;
    await snoozeMessage(msg.id, wake);
    uiStore.showToast("Snoozed for 3 hours", { variant: "success" });
  } else if (actionId === "snooze_tomorrow") {
    const d = new Date();
    d.setDate(d.getDate() + 1);
    d.setHours(9, 0, 0, 0);
    await snoozeMessage(msg.id, Math.floor(d.getTime() / 1000));
    uiStore.showToast("Snoozed until tomorrow 9:00 AM", { variant: "success" });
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
      <div
        v-if="mailStore.selectedIds.length > 1"
        class="px-3 py-1.5 bg-[var(--k-accent-bg)] border-b border-[var(--k-accent-border)] flex items-center justify-between gap-2 text-[12px]"
      >
        <span class="font-medium text-[var(--k-text-primary)]">
          {{ mailStore.selectedIds.length }} selected
        </span>
        <div class="flex items-center gap-1">
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] hover:bg-[var(--k-surface-hover)] text-[var(--k-text-primary)] cursor-pointer"
            title="Mark as read"
            @click="onBulkRead(true)"
          >
            <CheckCheck class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] hover:bg-[var(--k-surface-hover)] text-[var(--k-text-primary)] cursor-pointer"
            title="Mark as unread"
            @click="onBulkRead(false)"
          >
            <MailOpen class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] hover:bg-[var(--k-surface-hover)] text-[var(--k-text-primary)] cursor-pointer"
            title="Archive"
            @click="onBulkArchive"
          >
            <Archive class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] hover:bg-[var(--k-surface-hover)] text-[var(--k-danger-solid)] cursor-pointer"
            title="Delete"
            @click="onBulkDelete"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] hover:bg-[var(--k-surface-hover)] text-[var(--k-text-muted)] cursor-pointer"
            title="Clear selection"
            @click="mailStore.clearSelection()"
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <template v-if="isDraftsFolder && mailStore.drafts.length > 0 && !hasSearchFilter">
        <div
          v-for="draft in mailStore.drafts"
          :key="draft.id"
          class="px-3 py-2.5 border-b border-[var(--k-border-subtle)] cursor-pointer hover:bg-[var(--k-surface-hover)] transition-colors flex flex-col gap-1 select-none"
          @click="openDraft(draft)"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="flex items-center gap-1.5 min-w-0">
              <KBadge variant="accent">Local Draft</KBadge>
              <span class="text-[12px] text-[var(--k-text-secondary)] truncate">
                {{ draft.to.join(", ") || "No recipient" }}
              </span>
            </span>
            <button
              type="button"
              class="p-0.5 text-[var(--k-text-dim)] hover:text-[var(--k-danger-solid)] cursor-pointer shrink-0"
              title="Delete draft"
              @click.stop="mailStore.removeDraft(draft.id)"
            >
              <Trash2 class="w-3.5 h-3.5" />
            </button>
          </div>
          <span class="text-[12px] font-medium text-[var(--k-text-primary)] truncate">
            {{ draft.subject || "(No subject)" }}
          </span>
          <p class="text-[11px] text-[var(--k-text-muted)] line-clamp-1 m-0">
            {{ draft.body_text }}
          </p>
        </div>
      </template>

      <template v-if="displayRows.length > 0">
        <KContextMenu
          v-for="(row, index) in displayRows"
          :key="row.msg.id"
          :items="menuItemsFor(row.msg)"
          @select="onContextSelect($event, row.msg)"
        >
          <div
            class="px-3 py-2.5 border-b border-[var(--k-border-subtle)] cursor-pointer transition-colors flex flex-col gap-1 select-none"
            :class="
              mailStore.selectedMessageId === row.msg.id || mailStore.selectedIds.includes(row.msg.id)
                ? 'bg-[var(--k-accent-bg)]'
                : 'hover:bg-[var(--k-surface-hover)]'
            "
            @click="onRowClick($event, row.msg, index)"
          >
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-1.5 min-w-0">
                <span
                  v-if="row.hasUnread"
                  class="w-2 h-2 rounded-full bg-[var(--k-accent)] shrink-0"
                />
                <span
                  class="text-[13px] truncate"
                  :class="!row.hasUnread ? 'text-[var(--k-text-secondary)]' : 'font-semibold text-[var(--k-text-primary)]'"
                >
                  {{ row.msg.from_name || row.msg.from_addr }}
                </span>
                <span
                  v-if="row.threadCount > 1"
                  class="text-[10px] font-medium px-1.5 py-0.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[var(--k-text-muted)] leading-none shrink-0"
                >
                  {{ row.threadCount }}
                </span>
              </div>
              <span class="text-[11px] text-[var(--k-text-dim)] shrink-0">
                {{ formatDate(row.msg.date_unix) }}
              </span>
            </div>

            <div class="flex items-center justify-between gap-2">
              <span
                class="text-[12px] truncate"
                :class="!row.hasUnread ? 'text-[var(--k-text-secondary)]' : 'font-medium text-[var(--k-text-primary)]'"
              >
                {{ row.msg.subject || "(No subject)" }}
              </span>
              <div class="flex items-center gap-1 shrink-0">
                <Paperclip
                  v-if="row.msg.has_attachments"
                  class="w-3.5 h-3.5 text-[var(--k-text-dim)]"
                />
                <button
                  type="button"
                  class="cursor-pointer p-0.5"
                  @click.stop="mailStore.toggleStar(row.msg)"
                >
                  <Star
                    class="w-3.5 h-3.5"
                    :class="
                      row.msg.is_starred
                        ? 'fill-[var(--k-accent)] text-[var(--k-accent)]'
                        : 'text-[var(--k-text-dim)] hover:text-[var(--k-text-secondary)]'
                    "
                  />
                </button>
              </div>
            </div>

            <p class="text-[12px] text-[var(--k-text-muted)] line-clamp-1 m-0">
              {{ row.msg.snippet }}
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
