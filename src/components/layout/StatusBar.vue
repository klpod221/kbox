<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { Loader2 } from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();
</script>

<template>
  <footer
    class="h-[24px] shrink-0 px-3 flex items-center justify-between text-[11px] bg-[var(--k-bg-quaternary)] border-t border-[var(--k-border-subtle)] text-[var(--k-text-dim)] select-none"
  >
    <div class="flex items-center gap-3 min-w-0">
      <span
        class="flex items-center gap-1.5 truncate"
        :title="!uiStore.syncing && uiStore.syncError ? uiStore.syncError : undefined"
      >
        <Loader2 v-if="uiStore.syncing" class="w-3 h-3 animate-spin text-[var(--k-accent)] shrink-0" />
        <span
          v-else-if="uiStore.syncError"
          class="w-1.5 h-1.5 rounded-full bg-[var(--k-danger-solid)] shrink-0"
        />
        <span v-else class="w-1.5 h-1.5 rounded-full bg-[var(--k-accent)] shrink-0" />
        <span
          class="truncate"
          :class="!uiStore.syncing && uiStore.syncError ? 'text-[var(--k-danger-solid)]' : ''"
        >
          {{ !uiStore.syncing && uiStore.syncError ? uiStore.syncError : uiStore.syncStatus }}
        </span>
      </span>
      <span v-if="accountsStore.activeAccount" class="truncate">
        {{ accountsStore.activeAccount.email }}
      </span>
    </div>
    <div class="flex items-center gap-3 shrink-0">
      <span>{{ mailStore.messages.length }} messages</span>
    </div>
  </footer>
</template>
