// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { computed, onMounted, onUnmounted, ref } from "vue";

export type ViewportMode = "wide" | "medium" | "compact";

export function useViewport() {
  const width = ref(typeof window !== "undefined" ? window.innerWidth : 1280);

  const onResize = () => {
    width.value = window.innerWidth;
  };

  onMounted(() => {
    window.addEventListener("resize", onResize);
  });

  onUnmounted(() => {
    window.removeEventListener("resize", onResize);
  });

  const mode = computed<ViewportMode>(() => {
    if (width.value >= 1100) return "wide";
    if (width.value >= 760) return "medium";
    return "compact";
  });

  return { width, mode };
}
