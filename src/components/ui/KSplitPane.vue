<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref } from "vue";

export interface KSplitPaneProps {
  width: number;
  minWidth?: number;
  maxWidth?: number;
  defaultWidth?: number;
}

const props = withDefaults(defineProps<KSplitPaneProps>(), {
  minWidth: 160,
  maxWidth: 520,
  defaultWidth: 240,
});

const emit = defineEmits<{
  (e: "update:width", value: number): void;
}>();

const dragging = ref(false);

function startDrag(event: MouseEvent) {
  event.preventDefault();
  dragging.value = true;
  const startX = event.clientX;
  const startWidth = props.width;

  const onMove = (e: MouseEvent) => {
    const next = Math.min(
      props.maxWidth,
      Math.max(props.minWidth, startWidth + (e.clientX - startX)),
    );
    emit("update:width", next);
  };

  const onUp = () => {
    dragging.value = false;
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
  };

  window.addEventListener("mousemove", onMove);
  window.addEventListener("mouseup", onUp);
}

function resetWidth() {
  emit("update:width", props.defaultWidth);
}
</script>

<template>
  <div class="flex h-full min-w-0 flex-1">
    <div
      class="shrink-0 h-full overflow-hidden flex flex-col"
      :style="{ width: `${props.width}px` }"
    >
      <slot name="left" />
    </div>
    <div
      class="w-1 shrink-0 h-full cursor-col-resize relative group select-none"
      @mousedown="startDrag"
      @dblclick="resetWidth"
    >
      <div
        class="absolute inset-y-0 left-0 w-px transition-colors"
        :class="
          dragging
            ? 'bg-[var(--k-accent)] w-[2px]'
            : 'bg-[var(--k-border-subtle)] group-hover:bg-[var(--k-accent)]'
        "
      />
    </div>
    <div class="flex-1 min-w-0 h-full overflow-hidden flex flex-col">
      <slot name="right" />
    </div>
  </div>
</template>
