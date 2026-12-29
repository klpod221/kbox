<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
export interface KBadgeProps {
  variant?: "default" | "accent" | "success" | "danger";
}

const props = withDefaults(defineProps<KBadgeProps>(), {
  variant: "default",
});

const variantClass: Record<NonNullable<KBadgeProps["variant"]>, string> = {
  default:
    "bg-[var(--k-bg-secondary)] border-[var(--k-border-subtle)] text-[var(--k-text-muted)]",
  accent:
    "bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-accent)]",
  success:
    "bg-[var(--k-bg-secondary)] border-[var(--k-success)] text-[var(--k-success)]",
  danger:
    "bg-[var(--k-bg-secondary)] border-[var(--k-danger-solid)] text-[var(--k-danger-solid)]",
};
</script>

<template>
  <span
    class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded-[var(--k-radius-sm)] border text-[11px] leading-none whitespace-nowrap"
    :class="variantClass[props.variant]"
  >
    <slot />
  </span>
</template>
