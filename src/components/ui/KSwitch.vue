<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { SwitchRoot, SwitchThumb } from "reka-ui";

export interface KSwitchProps {
  modelValue: boolean;
  disabled?: boolean;
}

const props = withDefaults(defineProps<KSwitchProps>(), {
  disabled: false,
});

const emit = defineEmits<{
  (e: "update:modelValue", value: boolean): void;
}>();
</script>

<template>
  <SwitchRoot
    :model-value="props.modelValue"
    :disabled="props.disabled"
    class="w-[38px] h-[22px] rounded-full border p-[2px] relative inline-flex items-center transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed bg-[var(--k-bg-input)] border-[var(--k-border-input)] data-[state=checked]:bg-[var(--k-accent)] data-[state=checked]:border-[var(--k-accent)]"
    @update:model-value="emit('update:modelValue', $event)"
  >
    <SwitchThumb
      class="block w-[16px] h-[16px] rounded-full bg-white transition-transform translate-x-0 data-[state=checked]:translate-x-[16px]"
    />
  </SwitchRoot>
</template>
