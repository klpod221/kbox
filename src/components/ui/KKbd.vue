<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
defineProps<{
  keys: string;
}>();
</script>

<template>
  <kbd
    class="inline-flex items-center justify-center min-w-[22px] h-[20px] px-1.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] font-mono text-[11px] text-[var(--k-text-secondary)] leading-none"
  >
    {{ keys }}
  </kbd>
</template>
