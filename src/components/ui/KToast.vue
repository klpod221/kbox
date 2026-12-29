<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { CheckCircle2, AlertCircle, X } from "lucide-vue-next";

export interface KToastProps {
  open: boolean;
  message: string;
  variant?: "default" | "success" | "danger";
  actionLabel?: string;
}

const props = withDefaults(defineProps<KToastProps>(), {
  variant: "default",
  actionLabel: "",
});

const emit = defineEmits<{
  (e: "action"): void;
  (e: "close"): void;
}>();
</script>

<template>
  <Transition
    enter-active-class="transition duration-150 ease-out"
    enter-from-class="opacity-0 translate-y-2"
    enter-to-class="opacity-100 translate-y-0"
    leave-active-class="transition duration-100 ease-in"
    leave-from-class="opacity-100 translate-y-0"
    leave-to-class="opacity-0 translate-y-2"
  >
    <div
      v-if="props.open"
      class="fixed bottom-9 left-1/2 -translate-x-1/2 z-[90] flex items-center gap-2.5 px-3.5 py-2 rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border text-[12px] text-[var(--k-text-primary)] select-none max-w-[calc(100vw-32px)]"
      :class="
        props.variant === 'danger'
          ? 'border-[var(--k-danger-solid)]'
          : props.variant === 'success'
            ? 'border-[var(--k-success)]'
            : 'border-[var(--k-border-strong)]'
      "
    >
      <CheckCircle2
        v-if="props.variant === 'success'"
        class="w-3.5 h-3.5 text-[var(--k-success)] shrink-0"
      />
      <AlertCircle
        v-else-if="props.variant === 'danger'"
        class="w-3.5 h-3.5 text-[var(--k-danger-solid)] shrink-0"
      />
      <span class="truncate">{{ props.message }}</span>
      <button
        v-if="props.actionLabel"
        type="button"
        class="text-[var(--k-accent)] font-medium hover:underline cursor-pointer shrink-0"
        @click="emit('action')"
      >
        {{ props.actionLabel }}
      </button>
      <button
        type="button"
        class="text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)] cursor-pointer shrink-0"
        @click="emit('close')"
      >
        <X class="w-3.5 h-3.5" />
      </button>
    </div>
  </Transition>
</template>
