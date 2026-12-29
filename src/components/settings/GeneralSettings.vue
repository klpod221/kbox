<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref } from "vue";
import { Bell, SlidersHorizontal } from "lucide-vue-next";
import { sendTestNotification } from "../../api/settings";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";
import KSelect from "../ui/KSelect.vue";
import KSettingRow from "../ui/KSettingRow.vue";
import KSwitch from "../ui/KSwitch.vue";

const uiStore = useUiStore();
const testStatus = ref("");

async function onTestNotification() {
  testStatus.value = "";
  try {
    await sendTestNotification();
    testStatus.value = "Sent!";
  } catch (err) {
    testStatus.value = err instanceof Error ? err.message : String(err);
  }
}

const intervalOptions = [
  { label: "Manual", value: "0" },
  { label: "1 minute", value: "60" },
  { label: "3 minutes", value: "180" },
  { label: "5 minutes", value: "300" },
  { label: "15 minutes", value: "900" },
];

const windowOptions = [
  { label: "Last 30 days", value: "30" },
  { label: "Last 90 days", value: "90" },
  { label: "Last 1 year", value: "365" },
  { label: "All mail", value: "0" },
];

const syncIntervalStr = computed({
  get: () => String(uiStore.syncIntervalSecs),
  set: (val: string) => {
    uiStore.syncIntervalSecs = Number(val);
  },
});

const syncWindowStr = computed({
  get: () => String(uiStore.syncWindowDays),
  set: (val: string) => {
    uiStore.syncWindowDays = Number(val);
  },
});
</script>

<template>
  <div class="flex flex-col gap-4">
    <KSectionHeader
      title="General"
      description="Configure background syncing, privacy, and desktop notifications."
    >
      <template #icon>
        <SlidersHorizontal class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <KCard class="flex flex-col gap-4">
      <KSettingRow
        label="Auto-sync interval"
        description="How often KBox checks the active account for new mail."
      >
        <div class="w-[140px]">
          <KSelect
            v-model="syncIntervalStr"
            size="sm"
            :options="intervalOptions"
          />
        </div>
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Sync window"
        description="How far back KBox pre-indexes message headers in the background."
      >
        <div class="w-[140px]">
          <KSelect
            v-model="syncWindowStr"
            size="sm"
            :options="windowOptions"
          />
        </div>
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Remote images"
        description="Block external images by default to protect privacy."
      >
        <div class="flex gap-1.5">
          <KButton
            :variant="uiStore.remoteImagesPolicy === 'block' ? 'primary' : 'secondary'"
            size="sm"
            @click="uiStore.remoteImagesPolicy = 'block'"
          >
            Block
          </KButton>
          <KButton
            :variant="uiStore.remoteImagesPolicy === 'allow' ? 'primary' : 'secondary'"
            size="sm"
            @click="uiStore.remoteImagesPolicy = 'allow'"
          >
            Always load
          </KButton>
        </div>
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Conversation threading"
        description="Group related replies together in the message list and reader."
      >
        <KSwitch v-model="uiStore.conversationView" />
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Launch at startup"
        description="Automatically start KBox when you sign in to your computer."
      >
        <KSwitch v-model="uiStore.launchAtStartup" />
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Start minimized to tray"
        description="Launch KBox directly into the system tray without opening the main window."
      >
        <KSwitch v-model="uiStore.startMinimized" />
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Run in background"
        description="Keep KBox running in the system tray when the window is closed."
      >
        <KSwitch v-model="uiStore.closeToTray" />
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <KSettingRow
        label="Desktop notifications"
        description="Show a system notification when new messages arrive."
      >
        <div class="flex items-center gap-2.5">
          <KButton variant="secondary" size="sm" @click="onTestNotification">
            <Bell class="w-3.5 h-3.5" />
            <span>Test</span>
          </KButton>
          <KSwitch v-model="uiStore.notificationsEnabled" />
        </div>
      </KSettingRow>
      <div v-if="testStatus" class="text-[11px] text-[var(--k-text-muted)] text-right -mt-2">
        {{ testStatus }}
      </div>
    </KCard>
  </div>
</template>
