<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <div class="flex items-start justify-between gap-4">
    <div class="flex items-start gap-2.5 min-w-0">
      <div v-if="$slots.icon" class="mt-0.5 text-[var(--k-accent)] shrink-0">
        <slot name="icon" />
      </div>
      <div class="min-w-0">
        <h3 class="text-[15px] font-semibold m-0 text-[var(--k-text-primary)]">
          {{ title }}
        </h3>
        <p v-if="description" class="text-[12px] text-[var(--k-text-muted)] m-0 mt-0.5">
          {{ description }}
        </p>
      </div>
    </div>
    <div v-if="$slots.action" class="shrink-0">
      <slot name="action" />
    </div>
  </div>
</template>
