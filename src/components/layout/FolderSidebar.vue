<script setup lang="ts">
import {
  Archive,
  FileEdit,
  Folder,
  Inbox,
  Send,
  ShieldAlert,
  SquarePen,
  Trash2,
} from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useUiStore } from "../../stores/ui";
import type { FolderRole } from "../../api/tauri";
import KButton from "../ui/KButton.vue";

const accountsStore = useAccountsStore();
const uiStore = useUiStore();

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
      </div>
      <KButton variant="primary" class="w-full" @click="uiStore.activeModal = 'compose'">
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
        v-else
        class="px-2.5 py-6 text-center text-[12px] text-[var(--k-text-dim)]"
      >
        No account connected yet. Click <strong>+</strong> on the left rail to add one.
      </div>
    </div>
  </nav>
</template>
