<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref } from "vue";
import { Plus, Settings } from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useUiStore } from "../../stores/ui";
import KTooltip from "../ui/KTooltip.vue";
import logoUrl from "../../../assets/logo.svg";

const accountsStore = useAccountsStore();
const uiStore = useUiStore();
const failedAvatars = ref<Record<string, boolean>>({});

function initials(name: string, email: string): string {
  const source = name.trim() || email.trim() || "?";
  const parts = source.split(/\s+/).filter(Boolean);
  if (parts.length >= 2) {
    return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
  }
  return source.slice(0, 2).toUpperCase();
}
</script>

<template>
  <aside
    class="w-[52px] shrink-0 h-full flex flex-col items-center py-2.5 gap-2 bg-[var(--k-bg-quaternary)] border-r border-[var(--k-border-subtle)] select-none"
  >
    <KTooltip text="KBox">
      <img :src="logoUrl" alt="KBox" class="w-8 h-8 rounded-[8px] mb-1" />
    </KTooltip>

    <div class="w-6 h-px bg-[var(--k-border-subtle)]" />

    <div class="flex-1 flex flex-col items-center gap-1.5 overflow-y-auto w-full px-2">
      <KTooltip
        v-for="account in accountsStore.accounts"
        :key="account.id"
        :text="account.email"
      >
        <button
          type="button"
          class="w-9 h-9 rounded-[var(--k-radius-md)] text-[11px] font-semibold flex items-center justify-center overflow-hidden border cursor-pointer transition-colors"
          :class="
            account.avatar_url && !failedAvatars[account.id]
              ? accountsStore.activeAccountId === account.id
                ? 'p-[2px] border-[var(--k-accent)] bg-[var(--k-bg-quaternary)]'
                : 'p-[2px] border-[var(--k-border-subtle)] bg-[var(--k-bg-quaternary)] hover:border-[var(--k-border-strong)]'
              : accountsStore.activeAccountId === account.id
                ? 'bg-[var(--k-accent)] text-[var(--k-accent-contrast)] border-[var(--k-accent)]'
                : 'bg-[var(--k-bg-tertiary)] text-[var(--k-text-secondary)] border-[var(--k-border-subtle)] hover:bg-[var(--k-surface-hover)]'
          "
          @click="accountsStore.selectAccount(account.id)"
        >
          <img
            v-if="account.avatar_url && !failedAvatars[account.id]"
            :src="account.avatar_url"
            :alt="account.display_name || account.email"
            class="w-full h-full object-cover rounded-[calc(var(--k-radius-md)-2px)]"
            @error="failedAvatars[account.id] = true"
          />
          <template v-else>
            {{ initials(account.display_name, account.email) }}
          </template>
        </button>
      </KTooltip>

      <KTooltip text="Add Account">
        <button
          type="button"
          class="w-9 h-9 rounded-[var(--k-radius-md)] flex items-center justify-center border border-dashed border-[var(--k-border-strong)] text-[var(--k-text-muted)] hover:border-[var(--k-accent)] hover:text-[var(--k-accent)] cursor-pointer transition-colors"
          @click="uiStore.activeModal = 'add_account'"
        >
          <Plus class="w-4 h-4" />
        </button>
      </KTooltip>
    </div>

    <div class="flex flex-col items-center gap-1.5 pt-2 border-t border-[var(--k-border-subtle)] w-full">
      <KTooltip text="Settings">
        <button
          type="button"
          class="w-9 h-9 rounded-[var(--k-radius-md)] flex items-center justify-center text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer transition-colors"
          @click="uiStore.openSettings('appearance')"
        >
          <Settings class="w-4 h-4" />
        </button>
      </KTooltip>
    </div>
  </aside>
</template>
