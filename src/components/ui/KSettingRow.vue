<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
defineProps<{
  label: string;
  description?: string;
}>();
</script>

<template>
  <div class="flex items-center justify-between gap-4 py-0.5">
    <div class="flex flex-col gap-0.5 min-w-0">
      <span class="text-[13px] font-medium text-[var(--k-text-primary)]">
        {{ label }}
      </span>
      <span v-if="description" class="text-[12px] text-[var(--k-text-muted)]">
        {{ description }}
      </span>
    </div>
    <div class="shrink-0">
      <slot />
    </div>
  </div>
</template>
