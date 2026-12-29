<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  Info,
  KeyRound,
  Keyboard,
  Palette,
  SlidersHorizontal,
  Sparkles,
  Users,
} from "lucide-vue-next";
import { useUiStore, type SettingsTab } from "../../stores/ui";
import AboutSettings from "../settings/AboutSettings.vue";
import AccountsSettings from "../settings/AccountsSettings.vue";
import AppearanceSettings from "../settings/AppearanceSettings.vue";
import AutomationSettings from "../settings/AutomationSettings.vue";
import CredentialsSettings from "../settings/CredentialsSettings.vue";
import GeneralSettings from "../settings/GeneralSettings.vue";
import ShortcutsSettings from "../settings/ShortcutsSettings.vue";
import KButton from "../ui/KButton.vue";
import KModal from "../ui/KModal.vue";

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
}>();

const uiStore = useUiStore();

interface NavItem {
  id: SettingsTab;
  label: string;
  icon: typeof Palette;
  dividerBefore?: boolean;
}

const navItems: NavItem[] = [
  { id: "appearance", label: "Appearance", icon: Palette },
  { id: "general", label: "General", icon: SlidersHorizontal },
  { id: "accounts", label: "Accounts", icon: Users },
  { id: "credentials", label: "Credentials & Vault", icon: KeyRound, dividerBefore: true },
  { id: "automation", label: "Templates & Rules", icon: Sparkles },
  { id: "shortcuts", label: "Shortcuts", icon: Keyboard },
  { id: "about", label: "About", icon: Info, dividerBefore: true },
];

async function onSave() {
  await uiStore.saveSettings();
  emit("update:open", false);
}
</script>

<template>
  <KModal
    :open="props.open"
    title="Settings"
    max-width="820px"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex h-[500px] -m-4 overflow-hidden">
      <nav
        class="w-[200px] shrink-0 h-full p-3 bg-[var(--k-bg-primary)] border-r border-[var(--k-border-subtle)] flex flex-col gap-0.5 select-none"
      >
        <template v-for="item in navItems" :key="item.id">
          <div
            v-if="item.dividerBefore"
            class="h-px my-2 bg-[var(--k-border-subtle)]"
          />
          <button
            type="button"
            class="w-full h-[var(--k-control-md)] px-2.5 rounded-[var(--k-radius-md)] flex items-center gap-2 text-[13px] cursor-pointer transition-colors text-left"
            :class="
              uiStore.settingsTab === item.id
                ? 'bg-[var(--k-accent-bg)] text-[var(--k-text-primary)] font-medium border border-[var(--k-accent-border)]'
                : 'text-[var(--k-text-secondary)] border border-transparent hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)]'
            "
            @click="uiStore.settingsTab = item.id"
          >
            <component :is="item.icon" class="w-4 h-4 shrink-0" />
            <span class="truncate">{{ item.label }}</span>
          </button>
        </template>
      </nav>

      <div class="flex-1 min-w-0 h-full overflow-y-auto p-5 bg-[var(--k-bg-secondary)]">
        <AppearanceSettings v-if="uiStore.settingsTab === 'appearance'" />
        <GeneralSettings v-else-if="uiStore.settingsTab === 'general'" />
        <AccountsSettings v-else-if="uiStore.settingsTab === 'accounts'" />
        <CredentialsSettings v-else-if="uiStore.settingsTab === 'credentials'" />
        <AutomationSettings v-else-if="uiStore.settingsTab === 'automation'" />
        <ShortcutsSettings v-else-if="uiStore.settingsTab === 'shortcuts'" />
        <AboutSettings v-else />
      </div>
    </div>

    <template #footer>
      <KButton variant="ghost" @click="emit('update:open', false)">Close</KButton>
      <KButton variant="primary" @click="onSave">Save Preferences</KButton>
    </template>
  </KModal>
</template>
