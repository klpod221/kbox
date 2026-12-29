<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
export interface KButtonProps {
  variant?: "primary" | "secondary" | "ghost" | "danger";
  size?: "sm" | "md";
  type?: "button" | "submit" | "reset";
  disabled?: boolean;
}

const props = withDefaults(defineProps<KButtonProps>(), {
  variant: "secondary",
  size: "md",
  type: "button",
  disabled: false,
});

const variantClass: Record<NonNullable<KButtonProps["variant"]>, string> = {
  primary:
    "bg-[var(--k-accent)] text-[var(--k-accent-contrast)] border border-[var(--k-accent)] hover:bg-[var(--k-accent-hover)] font-medium",
  secondary:
    "bg-[var(--k-bg-tertiary)] text-[var(--k-text-primary)] border border-[var(--k-border-strong)] hover:bg-[var(--k-surface-hover)]",
  ghost:
    "bg-transparent text-[var(--k-text-secondary)] border border-transparent hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)]",
  danger:
    "bg-[var(--k-danger-solid)] text-white border border-[var(--k-danger-solid)] hover:opacity-90 font-medium",
};

const sizeClass: Record<NonNullable<KButtonProps["size"]>, string> = {
  sm: "h-[var(--k-control-sm)] px-2.5 text-[12px] rounded-[var(--k-radius-sm)] gap-1.5",
  md: "h-[var(--k-control-md)] px-3 text-[13px] rounded-[var(--k-radius-md)] gap-2",
};
</script>

<template>
  <button
    :type="props.type"
    :disabled="props.disabled"
    class="inline-flex items-center justify-center whitespace-nowrap select-none transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
    :class="[variantClass[props.variant], sizeClass[props.size]]"
  >
    <slot />
  </button>
</template>
