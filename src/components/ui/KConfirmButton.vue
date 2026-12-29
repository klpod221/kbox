<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onUnmounted, ref } from "vue";
import KButton from "./KButton.vue";

export interface KConfirmButtonProps {
  label?: string;
  confirmLabel?: string;
  size?: "sm" | "md";
  disabled?: boolean;
}

const props = withDefaults(defineProps<KConfirmButtonProps>(), {
  label: "Delete",
  confirmLabel: "Confirm?",
  size: "sm",
  disabled: false,
});

const emit = defineEmits<{
  (e: "confirm"): void;
}>();

const confirming = ref(false);
let resetTimer: ReturnType<typeof setTimeout> | null = null;

function onClick() {
  if (!confirming.value) {
    confirming.value = true;
    resetTimer = setTimeout(() => {
      confirming.value = false;
    }, 3000);
    return;
  }
  if (resetTimer) {
    clearTimeout(resetTimer);
    resetTimer = null;
  }
  confirming.value = false;
  emit("confirm");
}

onUnmounted(() => {
  if (resetTimer) clearTimeout(resetTimer);
});
</script>

<template>
  <KButton
    :variant="confirming ? 'danger' : 'ghost'"
    :size="props.size"
    :disabled="props.disabled"
    @click="onClick"
  >
    <slot v-if="!confirming" name="icon" />
    <span>{{ confirming ? props.confirmLabel : props.label }}</span>
  </KButton>
</template>
