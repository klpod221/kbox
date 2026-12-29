<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
export interface KInputProps {
  modelValue: string;
  inputId?: string;
  type?: string;
  placeholder?: string;
  disabled?: boolean;
}

const props = withDefaults(defineProps<KInputProps>(), {
  inputId: undefined,
  type: "text",
  placeholder: "",
  disabled: false,
});

const emit = defineEmits<{
  (e: "update:modelValue", value: string): void;
}>();

function onInput(event: Event) {
  const target = event.target as HTMLInputElement;
  emit("update:modelValue", target.value);
}
</script>

<template>
  <div
    class="flex items-center gap-2 h-[var(--k-control-md)] px-2.5 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] hover:border-[var(--k-border-input-hover)] focus-within:border-[var(--k-accent)] transition-colors"
  >
    <slot name="prefix" />
    <input
      :id="props.inputId"
      :type="props.type"
      :value="props.modelValue"
      :placeholder="props.placeholder"
      :disabled="props.disabled"
      class="flex-1 min-w-0 bg-transparent border-0 outline-none text-[13px] text-[var(--k-text-primary)] placeholder:text-[var(--k-text-dim)] disabled:opacity-50"
      @input="onInput"
    />
    <slot name="suffix" />
  </div>
</template>
