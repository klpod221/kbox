<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed } from "vue";
import { SlidersHorizontal } from "lucide-vue-next";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";
import KSelect from "../ui/KSelect.vue";
import KSettingRow from "../ui/KSettingRow.vue";
import KSwitch from "../ui/KSwitch.vue";

const uiStore = useUiStore();

const intervalOptions = [
  { label: "Manual", value: "0" },
  { label: "1 minute", value: "60" },
  { label: "3 minutes", value: "180" },
  { label: "5 minutes", value: "300" },
  { label: "15 minutes", value: "900" },
];

const syncIntervalStr = computed({
  get: () => String(uiStore.syncIntervalSecs),
  set: (val: string) => {
    uiStore.syncIntervalSecs = Number(val);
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
        <KSwitch v-model="uiStore.notificationsEnabled" />
      </KSettingRow>
    </KCard>
  </div>
</template>
