<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref } from "vue";
import {
  CheckCircle2,
  Coffee,
  Download,
  ExternalLink,
  Github,
  Heart,
  Loader2,
  RefreshCw,
  User,
} from "lucide-vue-next";
import { checkForUpdates, openExternalUrl } from "../../api/settings";
import type { UpdateInfo } from "../../api/client";
import pkg from "../../../package.json";
import logoUrl from "../../../assets/logo.svg";
import KBadge from "../ui/KBadge.vue";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";

const checking = ref(false);
const updateInfo = ref<UpdateInfo | null>(null);
const errorMsg = ref("");

async function onCheck() {
  checking.value = true;
  errorMsg.value = "";
  updateInfo.value = null;
  try {
    updateInfo.value = await checkForUpdates();
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    checking.value = false;
  }
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Hero Header -->
    <div class="pt-1 pb-1 flex flex-col items-center text-center">
      <img
        :src="logoUrl"
        alt="KBox"
        class="w-20 h-20 rounded-[18px] mb-2.5 shrink-0"
      />
      <h2 class="text-[22px] font-bold text-[var(--k-text-primary)] leading-tight">
        KBox
      </h2>
      <div class="mt-1.5 flex items-center justify-center gap-2">
        <KBadge variant="accent">v{{ pkg.version }}</KBadge>
        <KBadge>GPL-3.0-or-later</KBadge>
      </div>
      <p class="mt-2 max-w-[360px] text-[12px] text-[var(--k-text-muted)]">
        Modern Desktop Mail Client built with Tauri &amp; Vue
      </p>

      <div class="mt-2.5 flex items-center justify-center gap-2 flex-wrap">
        <KButton variant="secondary" size="sm" :disabled="checking" @click="onCheck">
          <Loader2 v-if="checking" class="w-3.5 h-3.5 animate-spin" />
          <RefreshCw v-else class="w-3.5 h-3.5" />
          <span>{{ checking ? "Checking..." : "Check for Updates" }}</span>
        </KButton>
        <KButton
          v-if="updateInfo?.available"
          variant="primary"
          size="sm"
          @click="openExternalUrl(updateInfo.releaseUrl)"
        >
          <Download class="w-3.5 h-3.5" />
          <span>Download v{{ updateInfo.latestVersion }}</span>
        </KButton>
      </div>

      <div
        v-if="updateInfo && !updateInfo.available"
        class="mt-2 flex items-center gap-1.5 text-[12px] text-[var(--k-success)]"
      >
        <CheckCircle2 class="w-3.5 h-3.5" />
        <span>You are up to date (v{{ updateInfo.currentVersion }}).</span>
      </div>

      <div v-if="errorMsg" class="mt-2 text-[12px] text-[var(--k-text-muted)]">
        {{ errorMsg }}
      </div>
    </div>

    <!-- Author & Repository Card -->
    <KCard class="flex flex-col gap-2.5 bg-[var(--k-bg-tertiary)]">
      <button
        type="button"
        class="flex items-center justify-between gap-3 w-full text-left cursor-pointer group"
        @click="openExternalUrl('https://klpod221.com')"
      >
        <span class="flex items-center gap-2 text-[12px] text-[var(--k-text-muted)]">
          <User class="w-3.5 h-3.5 shrink-0" />
          <span>Author</span>
        </span>
        <span class="flex items-center gap-1.5 text-[12px] font-medium text-[var(--k-text-primary)] group-hover:text-[var(--k-accent)] transition-colors">
          <span>Bùi Thanh Xuân (klpod221)</span>
          <ExternalLink class="w-3 h-3 text-[var(--k-text-dim)] group-hover:text-[var(--k-accent)]" />
        </span>
      </button>

      <div class="h-px bg-[var(--k-border-subtle)]" />

      <button
        type="button"
        class="flex items-center justify-between gap-3 w-full text-left cursor-pointer group"
        @click="openExternalUrl('https://github.com/klpod221/kbox')"
      >
        <span class="flex items-center gap-2 text-[12px] text-[var(--k-text-muted)]">
          <Github class="w-3.5 h-3.5 shrink-0" />
          <span>Repository</span>
        </span>
        <span class="flex items-center gap-1.5 text-[12px] font-medium text-[var(--k-text-primary)] group-hover:text-[var(--k-accent)] transition-colors">
          <span>klpod221/kbox</span>
          <ExternalLink class="w-3 h-3 text-[var(--k-text-dim)] group-hover:text-[var(--k-accent)]" />
        </span>
      </button>
    </KCard>

    <!-- Support Card -->
    <KCard class="flex flex-col gap-2.5 bg-[var(--k-bg-secondary)]">
      <div class="flex items-center gap-2">
        <Heart class="w-4 h-4 text-[#f43f5e] shrink-0" />
        <span class="text-[13px] font-semibold text-[var(--k-text-primary)]">
          Support KBox
        </span>
      </div>
      <p class="text-[12px] text-[var(--k-text-muted)]">
        If KBox improves your daily email workflow, consider sponsoring to support continuous updates and new features.
      </p>
      <div class="grid grid-cols-2 gap-2.5 pt-1">
        <button
          type="button"
          class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-[var(--k-radius-md)] border border-[rgba(236,72,153,0.35)] bg-[rgba(236,72,153,0.10)] hover:bg-[rgba(236,72,153,0.18)] hover:border-[rgba(236,72,153,0.55)] text-[12px] font-medium text-[var(--k-text-primary)] cursor-pointer transition-colors"
          @click="openExternalUrl('https://github.com/sponsors/klpod221')"
        >
          <span class="flex items-center gap-2">
            <Github class="w-3.5 h-3.5 text-[#f472b6]" />
            <span>GitHub Sponsors</span>
          </span>
          <ExternalLink class="w-3 h-3 text-[#f472b6]" />
        </button>

        <button
          type="button"
          class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-[var(--k-radius-md)] border border-[rgba(245,158,11,0.35)] bg-[rgba(245,158,11,0.10)] hover:bg-[rgba(245,158,11,0.18)] hover:border-[rgba(245,158,11,0.55)] text-[12px] font-medium text-[var(--k-text-primary)] cursor-pointer transition-colors"
          @click="openExternalUrl('https://www.buymeacoffee.com/klpod221')"
        >
          <span class="flex items-center gap-2">
            <Coffee class="w-3.5 h-3.5 text-[#f59e0b]" />
            <span>Buy Me a Coffee</span>
          </span>
          <ExternalLink class="w-3 h-3 text-[#f59e0b]" />
        </button>
      </div>
    </KCard>
  </div>
</template>
