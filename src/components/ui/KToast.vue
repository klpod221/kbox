<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { Check, Info, TriangleAlert, X } from "lucide-vue-next";

export type KToastKind = "success" | "error" | "warning" | "info";

export interface KToastItem {
  id: number;
  kind: KToastKind;
  text: string;
  actionLabel?: string;
}

defineProps<{
  toasts: KToastItem[];
}>();

const emit = defineEmits<{
  (e: "dismiss", id: number): void;
  (e: "action", id: number): void;
}>();

function borderClass(kind: KToastKind): string {
  switch (kind) {
    case "success":
      return "border-[#10b98166]";
    case "error":
      return "border-[var(--k-danger-solid)]/40";
    case "warning":
      return "border-[#f59e0b66]";
    case "info":
      return "border-[var(--k-accent-border)]";
  }
}

function iconBoxClass(kind: KToastKind): string {
  switch (kind) {
    case "success":
      return "bg-[#10b98122] text-[#34d399]";
    case "error":
      return "bg-[var(--k-danger-solid)]/15 text-[var(--k-danger-solid)]";
    case "warning":
      return "bg-[#f59e0b22] text-[#fbbf24]";
    case "info":
      return "bg-[var(--k-accent-bg)] text-[var(--k-accent)]";
  }
}

function iconFor(kind: KToastKind) {
  switch (kind) {
    case "success":
      return Check;
    case "error":
      return X;
    case "warning":
      return TriangleAlert;
    case "info":
      return Info;
  }
}
</script>

<template>
  <div
    class="fixed bottom-9 right-4 z-[90] flex flex-col gap-2 pointer-events-none"
    aria-live="polite"
  >
    <TransitionGroup
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="opacity-0 translate-x-3"
      enter-to-class="opacity-100 translate-x-0"
      leave-active-class="transition duration-100 ease-in"
      leave-from-class="opacity-100 translate-x-0"
      leave-to-class="opacity-0 translate-x-3"
    >
      <div
        v-for="toast in toasts"
        :key="toast.id"
        class="pointer-events-auto min-w-[280px] max-w-[460px] px-3.5 py-2.5 rounded-[var(--k-radius-lg)] bg-[var(--k-bg-tertiary)] border shadow-lg flex items-center gap-3 select-none"
        :class="borderClass(toast.kind)"
      >
        <div
          class="p-1.5 rounded-[var(--k-radius-md)] shrink-0 flex items-center justify-center"
          :class="iconBoxClass(toast.kind)"
        >
          <component :is="iconFor(toast.kind)" class="w-3.5 h-3.5" />
        </div>

        <span class="flex-1 min-w-0 text-[12px] text-[var(--k-text-secondary)] break-words">
          {{ toast.text }}
        </span>

        <button
          v-if="toast.actionLabel"
          type="button"
          class="text-[12px] font-medium text-[var(--k-accent)] hover:underline cursor-pointer shrink-0"
          @click="emit('action', toast.id)"
        >
          {{ toast.actionLabel }}
        </button>

        <button
          type="button"
          class="p-1 rounded-[var(--k-radius-md)] hover:bg-[var(--k-surface-hover)] text-[var(--k-text-muted)] cursor-pointer shrink-0 transition-colors"
          aria-label="Dismiss"
          @click="emit('dismiss', toast.id)"
        >
          <X class="w-3.5 h-3.5" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>
