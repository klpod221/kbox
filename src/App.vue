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
import KToast from "./components/ui/KToast.vue";
import { useViewport } from "./composables/useViewport";
import { installAutoSync } from "./services/autoSync";
import { installShortcuts } from "./services/shortcuts";
import { installSyncEvents } from "./services/syncEvents";
import { useAccountsStore } from "./stores/accounts";
import { useMailStore } from "./stores/mail";
import { useUiStore } from "./stores/ui";

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();
const { mode } = useViewport();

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

  if (accountsStore.activeAccountId) {
    void accountsStore.syncActiveAccount();
  }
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
      <div class="flex-1 min-h-0 flex relative overflow-hidden">
        <AccountRail />

        <!-- Wide: Full 3-column layout -->
        <KSplitPane
          v-if="mode === 'wide'"
          v-model:width="uiStore.folderWidth"
          :min-width="180"
          :max-width="340"
          :default-width="228"
        >
          <template #left>
            <FolderSidebar />
          </template>
          <template #right>
            <KSplitPane
              v-model:width="uiStore.listWidth"
              :min-width="240"
              :max-width="500"
              :default-width="330"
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

        <!-- Medium: List + Reader side-by-side, Folders in drawer -->
        <template v-else-if="mode === 'medium'">
          <KSplitPane
            v-model:width="uiStore.listWidth"
            :min-width="240"
            :max-width="420"
            :default-width="300"
          >
            <template #left>
              <MessageList />
            </template>
            <template #right>
              <MessageReader />
            </template>
          </KSplitPane>
        </template>

        <!-- Compact: Master–Detail + Folders in drawer -->
        <template v-else>
          <div class="flex-1 min-w-0 h-full overflow-hidden">
            <MessageReader v-if="mailStore.selectedMessage" />
            <MessageList v-else />
          </div>
        </template>

        <!-- Slide-over Folder Drawer (medium & compact) -->
        <template v-if="mode !== 'wide' && uiStore.drawerOpen">
          <div
            class="fixed inset-0 z-30 bg-black/50"
            @click="uiStore.drawerOpen = false"
          />
          <div
            class="fixed top-0 bottom-0 left-[52px] z-40 w-[240px] max-w-[calc(100vw-60px)] border-r border-[var(--k-border-strong)] bg-[var(--k-bg-secondary)]"
          >
            <FolderSidebar />
          </div>
        </template>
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

    <KToast
      :open="uiStore.toast.open"
      :message="uiStore.toast.message"
      :variant="uiStore.toast.variant"
      :action-label="uiStore.toast.actionLabel"
      @action="uiStore.toast.onAction?.(); uiStore.dismissToast()"
      @close="uiStore.dismissToast()"
    />
  </TooltipProvider>
</template>
