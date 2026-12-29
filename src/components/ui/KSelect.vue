<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { Check, ChevronDown } from "lucide-vue-next";
import {
  SelectContent,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from "reka-ui";

export interface KSelectOption {
  label: string;
  value: string;
}

export interface KSelectProps {
  modelValue: string;
  options: KSelectOption[];
  placeholder?: string;
  size?: "sm" | "md";
  disabled?: boolean;
}

const props = withDefaults(defineProps<KSelectProps>(), {
  placeholder: "Select...",
  size: "md",
  disabled: false,
});

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

function onUpdate(val: unknown) {
  if (typeof val === "string") {
    emit("update:modelValue", val);
  }
}
</script>

<template>
  <SelectRoot :model-value="props.modelValue" :disabled="props.disabled" @update:model-value="onUpdate">
    <SelectTrigger
      class="inline-flex items-center justify-between gap-2 w-full bg-[var(--k-bg-input)] border border-[var(--k-border-input)] hover:border-[var(--k-border-input-hover)] focus:border-[var(--k-accent)] text-[var(--k-text-primary)] outline-none cursor-pointer transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
      :class="
        props.size === 'sm'
          ? 'h-[var(--k-control-sm)] px-2.5 rounded-[var(--k-radius-sm)] text-[12px]'
          : 'h-[var(--k-control-md)] px-2.5 rounded-[var(--k-radius-md)] text-[12px]'
      "
    >
      <SelectValue :placeholder="props.placeholder" class="truncate text-left" />
      <ChevronDown class="w-3.5 h-3.5 text-[var(--k-text-dim)] shrink-0" />
    </SelectTrigger>

    <SelectPortal>
      <SelectContent
        position="popper"
        :side-offset="4"
        class="z-[70] min-w-[var(--reka-select-trigger-width)] max-h-[240px] overflow-hidden rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] text-[var(--k-text-primary)]"
      >
        <SelectViewport class="p-1">
          <SelectItem
            v-for="opt in props.options"
            :key="opt.value"
            :value="opt.value"
            class="relative flex items-center justify-between gap-3 px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] text-[var(--k-text-primary)] outline-none cursor-pointer select-none data-[highlighted]:bg-[var(--k-accent-bg)] data-[state=checked]:text-[var(--k-accent)]"
          >
            <SelectItemText>{{ opt.label }}</SelectItemText>
            <SelectItemIndicator>
              <Check class="w-3.5 h-3.5 text-[var(--k-accent)]" />
            </SelectItemIndicator>
          </SelectItem>
        </SelectViewport>
      </SelectContent>
    </SelectPortal>
  </SelectRoot>
</template>
