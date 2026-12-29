<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { Keyboard } from "lucide-vue-next";
import KCard from "../ui/KCard.vue";
import KKbd from "../ui/KKbd.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";

const shortcuts = [
  { label: "Next message", keys: "j" },
  { label: "Previous message", keys: "k" },
  { label: "Compose new message", keys: "c" },
  { label: "Reply", keys: "r" },
  { label: "Reply all", keys: "a" },
  { label: "Archive selected message(s)", keys: "e" },
  { label: "Delete selected message(s)", keys: "#" },
  { label: "Focus search bar", keys: "/" },
  { label: "Close modal", keys: "Esc" },
];
</script>

<template>
  <div class="flex flex-col gap-4">
    <KSectionHeader
      title="Shortcuts"
      description="Keyboard shortcuts active when not typing inside an input."
    >
      <template #icon>
        <Keyboard class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <KCard :padded="false" class="divide-y divide-[var(--k-border-subtle)]">
      <div
        v-for="item in shortcuts"
        :key="item.keys"
        class="flex items-center justify-between px-4 py-2.5"
      >
        <span class="text-[13px] text-[var(--k-text-secondary)]">{{ item.label }}</span>
        <KKbd :keys="item.keys" />
      </div>
    </KCard>
  </div>
</template>
