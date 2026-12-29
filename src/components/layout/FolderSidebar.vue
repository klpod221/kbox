<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  Archive,
  FileEdit,
  Folder,
  Inbox,
  PenLine,
  RefreshCw,
  Send,
  ShieldAlert,
  Trash2,
} from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import type { Folder as FolderModel, FolderRole } from "../../api/client";
import KContextMenu, { type KContextMenuItemDef } from "../ui/KContextMenu.vue";
import KKbd from "../ui/KKbd.vue";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

function folderMenuItems(folder: FolderModel): KContextMenuItemDef[] {
  const items: KContextMenuItemDef[] = [{ id: "sync", label: "Sync folder" }];
  if (folder.unread_count > 0) {
    items.push({ id: "mark_all_read", label: "Mark all as read" });
  }
  if (folder.role === "trash" || folder.role === "spam") {
    items.push({
      id: "empty",
      label: folder.role === "trash" ? "Empty Trash" : "Empty Spam",
      danger: true,
      separatorBefore: true,
    });
  }
  return items;
}

async function onFolderContext(actionId: string, folder: FolderModel) {
  if (actionId === "sync") {
    await accountsStore.syncFolder(folder.id);
    uiStore.showToast(`Synced ${folder.display_name}`, { variant: "success" });
  } else if (actionId === "mark_all_read") {
    const count = await mailStore.markAllReadInFolder(folder.id);
    uiStore.showToast(`Marked ${count} message${count === 1 ? "" : "s"} as read`, {
      variant: "success",
    });
  } else if (actionId === "empty") {
    const count = await mailStore.emptyFolderAction(folder.id);
    uiStore.showToast(`Emptied ${folder.display_name} (${count})`, {
      variant: "success",
    });
  }
}

async function onSync() {
  await accountsStore.syncActiveAccount();
  if (accountsStore.activeFolder && accountsStore.activeFolder.role !== "inbox") {
    await accountsStore.syncFolder(accountsStore.activeFolder.id);
  }
  await mailStore.loadMessages();
}

function iconForRole(role: FolderRole) {
  switch (role) {
    case "inbox":
      return Inbox;
    case "drafts":
      return FileEdit;
    case "sent":
      return Send;
    case "archive":
      return Archive;
    case "spam":
      return ShieldAlert;
    case "trash":
      return Trash2;
    default:
      return Folder;
  }
}
</script>

<template>
  <nav class="h-full flex flex-col bg-[var(--k-bg-secondary)] select-none">
    <div class="px-3 pt-3 pb-2.5 border-b border-[var(--k-border-subtle)] flex flex-col gap-3">
      <div class="flex items-start justify-between gap-2 min-w-0">
        <div class="min-w-0 flex flex-col">
          <span class="text-[13px] font-semibold truncate text-[var(--k-text-primary)] leading-snug">
            {{ accountsStore.activeAccount?.display_name || "KBox Mail" }}
          </span>
          <span
            v-if="accountsStore.activeAccount?.email"
            class="text-[11px] truncate text-[var(--k-text-muted)] leading-snug"
            :title="accountsStore.activeAccount.email"
          >
            {{ accountsStore.activeAccount.email }}
          </span>
        </div>
        <button
          v-if="accountsStore.activeAccount"
          type="button"
          class="w-7 h-7 shrink-0 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer disabled:opacity-50 transition-colors"
          :disabled="uiStore.syncing"
          title="Sync account"
          @click="onSync"
        >
          <RefreshCw class="w-3.5 h-3.5" :class="uiStore.syncing ? 'animate-spin' : ''" />
        </button>
      </div>

      <button
        type="button"
        class="w-full h-[36px] px-3 rounded-[var(--k-radius-md)] bg-[var(--k-accent-bg)] hover:bg-[var(--k-accent)] text-[var(--k-text-primary)] hover:text-[var(--k-accent-contrast)] border border-[var(--k-accent-border)] hover:border-[var(--k-accent)] flex items-center justify-between gap-2 text-[13px] font-medium cursor-pointer transition-colors group"
        @click="uiStore.openCompose({ kind: 'new' }); uiStore.drawerOpen = false"
      >
        <span class="flex items-center gap-2">
          <PenLine class="w-4 h-4 shrink-0 text-[var(--k-accent)] group-hover:text-[var(--k-accent-contrast)] transition-colors" />
          <span>New Mail</span>
        </span>
        <KKbd keys="C" class="text-[10px] group-hover:bg-transparent group-hover:border-current/40 group-hover:text-[var(--k-accent-contrast)]" />
      </button>
    </div>

    <div class="flex-1 overflow-y-auto p-2 flex flex-col gap-0.5">
      <template v-if="accountsStore.folders.length > 0">
        <KContextMenu
          v-for="folder in accountsStore.folders"
          :key="folder.id"
          :items="folderMenuItems(folder)"
          @select="onFolderContext($event, folder)"
        >
          <button
            type="button"
            class="w-full flex items-center justify-between gap-2 px-2.5 h-[var(--k-control-md)] rounded-[var(--k-radius-md)] text-[13px] cursor-pointer transition-colors"
            :class="
              accountsStore.activeFolderId === folder.id
                ? 'bg-[var(--k-accent-bg)] text-[var(--k-text-primary)] font-medium border border-[var(--k-accent-border)]'
                : 'text-[var(--k-text-secondary)] border border-transparent hover:bg-[var(--k-surface-hover)]'
            "
            @click="accountsStore.selectFolder(folder.id)"
          >
            <span class="flex items-center gap-2 min-w-0">
              <component :is="iconForRole(folder.role)" class="w-4 h-4 shrink-0" />
              <span class="truncate">{{ folder.display_name }}</span>
            </span>
            <span
              v-if="folder.unread_count > 0"
              class="text-[11px] font-semibold px-1.5 py-0.5 rounded-[var(--k-radius-sm)] bg-[var(--k-accent)] text-[var(--k-accent-contrast)] leading-none"
            >
              {{ folder.unread_count }}
            </span>
          </button>
        </KContextMenu>
      </template>

      <div
        v-else-if="accountsStore.activeAccount"
        class="px-2.5 py-6 text-center text-[12px] text-[var(--k-text-dim)]"
      >
        {{
          uiStore.syncing
            ? "Syncing folders..."
            : "No folders synced yet. Click refresh above."
        }}
      </div>

      <div
        v-else
        class="px-2.5 py-6 text-center text-[12px] text-[var(--k-text-dim)]"
      >
        No account connected yet. Click <strong>+</strong> on the left rail to add one.
      </div>
    </div>
  </nav>
</template>
