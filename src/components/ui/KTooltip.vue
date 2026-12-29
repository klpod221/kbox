<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import {
  TooltipContent,
  TooltipPortal,
  TooltipRoot,
  TooltipTrigger,
} from "reka-ui";

export interface KTooltipProps {
  text: string;
  side?: "top" | "right" | "bottom" | "left";
}

const props = withDefaults(defineProps<KTooltipProps>(), {
  side: "right",
});
</script>

<template>
  <TooltipRoot>
    <TooltipTrigger as-child>
      <slot />
    </TooltipTrigger>
    <TooltipPortal>
      <TooltipContent
        :side="props.side"
        :side-offset="6"
        class="z-50 px-2 py-1 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] text-[12px] text-[var(--k-text-primary)] select-none"
      >
        {{ props.text }}
      </TooltipContent>
    </TooltipPortal>
  </TooltipRoot>
</template>
