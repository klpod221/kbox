<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  Archive,
  FileEdit,
  Folder,
  Inbox,
  RefreshCw,
  Send,
  ShieldAlert,
  SquarePen,
  Trash2,
} from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import type { FolderRole } from "../../api/client";
import KButton from "../ui/KButton.vue";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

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
    <div class="p-3 border-b border-[var(--k-border-subtle)] flex flex-col gap-2.5">
      <div class="flex items-center justify-between gap-2 min-w-0">
        <span class="text-[13px] font-semibold truncate text-[var(--k-text-primary)]">
          {{ accountsStore.activeAccount?.display_name ?? "KBox Mail" }}
        </span>
        <button
          v-if="accountsStore.activeAccount"
          type="button"
          class="w-6 h-6 shrink-0 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer disabled:opacity-50"
          :disabled="uiStore.syncing"
          title="Sync account"
          @click="onSync"
        >
          <RefreshCw class="w-3.5 h-3.5" :class="uiStore.syncing ? 'animate-spin' : ''" />
        </button>
      </div>
      <KButton variant="primary" class="w-full" @click="uiStore.openCompose({ kind: 'new' })">
        <SquarePen class="w-4 h-4" />
        <span>Compose</span>
      </KButton>
    </div>

    <div class="flex-1 overflow-y-auto p-2 flex flex-col gap-0.5">
      <template v-if="accountsStore.folders.length > 0">
        <button
          v-for="folder in accountsStore.folders"
          :key="folder.id"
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
