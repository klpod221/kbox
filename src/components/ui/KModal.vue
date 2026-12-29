<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from "reka-ui";
import { X } from "lucide-vue-next";

export interface KModalProps {
  open: boolean;
  title: string;
  description?: string;
  maxWidth?: string;
}

const props = withDefaults(defineProps<KModalProps>(), {
  description: "",
  maxWidth: "520px",
});

const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
}>();
</script>

<template>
  <DialogRoot :open="props.open" @update:open="emit('update:open', $event)">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-50 bg-black/55" />
      <DialogContent
        class="fixed left-1/2 top-1/2 z-50 -translate-x-1/2 -translate-y-1/2 w-[calc(100vw-32px)] rounded-[var(--k-radius-lg)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] text-[var(--k-text-primary)] flex flex-col max-h-[85vh]"
        :style="{ maxWidth: props.maxWidth }"
      >
        <div
          class="flex items-center justify-between px-4 py-3 border-b border-[var(--k-border-subtle)]"
        >
          <div class="min-w-0">
            <DialogTitle class="text-[14px] font-semibold text-[var(--k-text-primary)]">
              {{ props.title }}
            </DialogTitle>
            <DialogDescription
              v-if="props.description"
              class="text-[12px] text-[var(--k-text-muted)] mt-0.5"
            >
              {{ props.description }}
            </DialogDescription>
          </div>
          <DialogClose
            class="w-7 h-7 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
            aria-label="Close"
          >
            <X class="w-4 h-4" />
          </DialogClose>
        </div>
        <div class="p-4 overflow-y-auto flex-1">
          <slot />
        </div>
        <div
          v-if="$slots.footer"
          class="flex items-center justify-end gap-2 px-4 py-3 border-t border-[var(--k-border-subtle)] bg-[var(--k-bg-tertiary)] rounded-b-[var(--k-radius-lg)]"
        >
          <slot name="footer" />
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
