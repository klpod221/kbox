<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { TooltipProvider } from "reka-ui";
import AccountRail from "./components/layout/AccountRail.vue";
import FolderSidebar from "./components/layout/FolderSidebar.vue";
import MessageList from "./components/layout/MessageList.vue";
import MessageReader from "./components/layout/MessageReader.vue";
import StatusBar from "./components/layout/StatusBar.vue";
import AddAccountModal from "./components/modals/AddAccountModal.vue";
import ComposeModal from "./components/modals/ComposeModal.vue";
import SettingsModal from "./components/modals/SettingsModal.vue";
import KSplitPane from "./components/ui/KSplitPane.vue";
import { installAutoSync } from "./services/autoSync";
import { installShortcuts } from "./services/shortcuts";
import { installSyncEvents } from "./services/syncEvents";
import { useAccountsStore } from "./stores/accounts";
import { useUiStore } from "./stores/ui";

const accountsStore = useAccountsStore();
const uiStore = useUiStore();
let cleanupShortcuts: (() => void) | null = null;
let cleanupAutoSync: (() => void) | null = null;
let cleanupSyncEvents: (() => void) | null = null;

onMounted(async () => {
  await uiStore.loadSettings();
  await accountsStore.loadPresets();
  await accountsStore.loadAccounts();
  cleanupShortcuts = installShortcuts();
  cleanupAutoSync = installAutoSync();
  cleanupSyncEvents = installSyncEvents();
});

onUnmounted(() => {
  cleanupShortcuts?.();
  cleanupAutoSync?.();
  cleanupSyncEvents?.();
});
</script>

<template>
  <TooltipProvider :delay-duration="250">
    <div class="w-full h-full flex flex-col bg-[var(--k-bg-primary)] text-[var(--k-text-primary)]">
      <div class="flex-1 min-h-0 flex">
        <AccountRail />
        <KSplitPane
          v-model:width="uiStore.folderWidth"
          :min-width="160"
          :max-width="340"
          :default-width="216"
        >
          <template #left>
            <FolderSidebar />
          </template>
          <template #right>
            <KSplitPane
              v-model:width="uiStore.listWidth"
              :min-width="240"
              :max-width="520"
              :default-width="340"
            >
              <template #left>
                <MessageList />
              </template>
              <template #right>
                <MessageReader />
              </template>
            </KSplitPane>
          </template>
        </KSplitPane>
      </div>
      <StatusBar />
    </div>

    <AddAccountModal
      :open="uiStore.activeModal === 'add_account'"
      @update:open="(v) => (uiStore.activeModal = v ? 'add_account' : null)"
    />

    <ComposeModal
      :open="uiStore.activeModal === 'compose'"
      @update:open="(v) => (uiStore.activeModal = v ? 'compose' : null)"
    />

    <SettingsModal
      :open="uiStore.activeModal === 'settings'"
      @update:open="(v) => (uiStore.activeModal = v ? 'settings' : null)"
    />
  </TooltipProvider>
</template>
