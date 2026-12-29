<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
export interface KCardProps {
  padded?: boolean;
}

const props = withDefaults(defineProps<KCardProps>(), {
  padded: true,
});
</script>

<template>
  <div
    class="rounded-[var(--k-radius-md)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)]"
    :class="props.padded ? 'p-4' : ''"
  >
    <slot />
  </div>
</template>
