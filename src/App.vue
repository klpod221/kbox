<script setup lang="ts">
import { onMounted } from "vue";
import { TooltipProvider } from "reka-ui";
import AccountRail from "./components/layout/AccountRail.vue";
import FolderSidebar from "./components/layout/FolderSidebar.vue";
import MessageList from "./components/layout/MessageList.vue";
import MessageReader from "./components/layout/MessageReader.vue";
import StatusBar from "./components/layout/StatusBar.vue";
import KModal from "./components/ui/KModal.vue";
import KSplitPane from "./components/ui/KSplitPane.vue";
import KButton from "./components/ui/KButton.vue";
import { useAccountsStore } from "./stores/accounts";
import { useUiStore } from "./stores/ui";

const accountsStore = useAccountsStore();
const uiStore = useUiStore();

onMounted(async () => {
  await uiStore.loadSettings();
  await accountsStore.loadAccounts();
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

    <KModal
      :open="uiStore.activeModal === 'add_account'"
      title="Add Email Account"
      description="IMAP/SMTP & OAuth2 PKCE (Gmail & Outlook) will be wired in Milestone 2."
      @update:open="(v) => (uiStore.activeModal = v ? 'add_account' : null)"
    >
      <p class="text-[13px] text-[var(--k-text-secondary)] m-0">
        Foundation scaffold is ready. Proceed to Milestone 2 to connect Gmail, Outlook, iCloud, Fastmail, Zoho, Proton Bridge, or custom IMAP/SMTP servers.
      </p>
      <template #footer>
        <KButton variant="primary" @click="uiStore.activeModal = null">Got it</KButton>
      </template>
    </KModal>

    <KModal
      :open="uiStore.activeModal === 'compose'"
      title="New Message"
      description="Full composer with attachments and draft auto-save arrives in Milestone 3."
      @update:open="(v) => (uiStore.activeModal = v ? 'compose' : null)"
    >
      <p class="text-[13px] text-[var(--k-text-secondary)] m-0">
        Composer UI placeholder for Milestone 1 preview.
      </p>
      <template #footer>
        <KButton variant="secondary" @click="uiStore.activeModal = null">Close</KButton>
      </template>
    </KModal>

    <KModal
      :open="uiStore.activeModal === 'settings'"
      title="Settings"
      description="Appearance and sync preferences."
      @update:open="(v) => (uiStore.activeModal = v ? 'settings' : null)"
    >
      <div class="flex items-center justify-between py-2">
        <span class="text-[13px] text-[var(--k-text-primary)]">Theme</span>
        <KButton variant="secondary" size="sm" @click="uiStore.toggleTheme">
          Switch to {{ uiStore.theme === "dark" ? "Light" : "Dark" }}
        </KButton>
      </div>
      <template #footer>
        <KButton variant="primary" @click="uiStore.activeModal = null">Done</KButton>
      </template>
    </KModal>
  </TooltipProvider>
</template>
