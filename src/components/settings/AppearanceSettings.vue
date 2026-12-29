<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { Palette } from "lucide-vue-next";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KInput from "../ui/KInput.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";
import KSettingRow from "../ui/KSettingRow.vue";
import KSwitch from "../ui/KSwitch.vue";

const uiStore = useUiStore();

const presets = [
  { name: "Amber", hex: "" },
  { name: "Sky", hex: "#0ea5e9" },
  { name: "Lime", hex: "#84cc16" },
  { name: "Violet", hex: "#8b5cf6" },
  { name: "Rose", hex: "#f43f5e" },
  { name: "Teal", hex: "#14b8a6" },
  { name: "Indigo", hex: "#6366f1" },
];

function swatchColor(hex: string): string {
  if (hex) return hex;
  return uiStore.theme === "light" ? "#d97706" : "#f59e0b";
}

function isSelected(hex: string): boolean {
  return uiStore.accentHex.toLowerCase() === hex.toLowerCase();
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <KSectionHeader
      title="Appearance"
      description="Customize color mode and accent palette across KBox."
    >
      <template #icon>
        <Palette class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <KCard class="flex flex-col gap-4">
      <KSettingRow
        label="Light Mode"
        description="Switch between calm dark and crisp light surfaces."
      >
        <KSwitch
          :model-value="uiStore.theme === 'light'"
          @update:model-value="uiStore.applyTheme($event ? 'light' : 'dark')"
        />
      </KSettingRow>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <div class="flex flex-col gap-3">
        <div class="flex items-center justify-between gap-2">
          <div class="flex flex-col gap-0.5">
            <span class="text-[13px] font-medium text-[var(--k-text-primary)]">
              Accent Color
            </span>
            <span class="text-[12px] text-[var(--k-text-muted)]">
              Amber default matches the KBox icon.
            </span>
          </div>
          <KButton variant="secondary" size="sm" @click="uiStore.applyAccent('')">
            Reset Amber
          </KButton>
        </div>

        <div class="flex items-center gap-2 flex-wrap">
          <button
            v-for="preset in presets"
            :key="preset.name"
            type="button"
            class="h-[var(--k-control-sm)] px-2.5 rounded-[var(--k-radius-sm)] border inline-flex items-center gap-1.5 text-[12px] cursor-pointer transition-colors"
            :class="
              isSelected(preset.hex)
                ? 'bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-text-primary)] font-medium'
                : 'bg-[var(--k-bg-secondary)] border-[var(--k-border-subtle)] text-[var(--k-text-secondary)] hover:bg-[var(--k-surface-hover)]'
            "
            @click="uiStore.applyAccent(preset.hex)"
          >
            <span
              class="w-3 h-3 rounded-full shrink-0 border border-black/15"
              :style="{ backgroundColor: swatchColor(preset.hex) }"
            />
            <span>{{ preset.name }}</span>
          </button>
        </div>

        <div class="w-[180px]">
          <KInput
            :model-value="uiStore.accentHex"
            placeholder="#f59e0b"
            @update:model-value="uiStore.applyAccent($event)"
          />
        </div>
      </div>
    </KCard>
  </div>
</template>
