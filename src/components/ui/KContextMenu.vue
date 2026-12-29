<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuPortal,
  ContextMenuRoot,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from "reka-ui";

export interface KContextMenuItemDef {
  id: string;
  label: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  separatorBefore?: boolean;
}

defineProps<{
  items: KContextMenuItemDef[];
}>();

const emit = defineEmits<{
  (e: "select", id: string): void;
}>();
</script>

<template>
  <ContextMenuRoot>
    <ContextMenuTrigger as-child>
      <slot />
    </ContextMenuTrigger>
    <ContextMenuPortal>
      <ContextMenuContent
        class="z-50 min-w-[180px] p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] text-[var(--k-text-primary)] select-none"
      >
        <template v-for="item in items" :key="item.id">
          <ContextMenuSeparator
            v-if="item.separatorBefore"
            class="h-px my-1 bg-[var(--k-border-subtle)]"
          />
          <ContextMenuItem
            :disabled="item.disabled"
            class="flex items-center justify-between gap-4 px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] outline-none cursor-pointer data-[highlighted]:bg-[var(--k-accent-bg)] data-[highlighted]:text-[var(--k-text-primary)] data-[disabled]:opacity-40 data-[disabled]:cursor-not-allowed"
            :class="item.danger ? 'text-[var(--k-danger-solid)]' : 'text-[var(--k-text-primary)]'"
            @select="emit('select', item.id)"
          >
            <span>{{ item.label }}</span>
            <span
              v-if="item.shortcut"
              class="text-[11px] text-[var(--k-text-dim)] font-mono"
            >
              {{ item.shortcut }}
            </span>
          </ContextMenuItem>
        </template>
      </ContextMenuContent>
    </ContextMenuPortal>
  </ContextMenuRoot>
</template>
