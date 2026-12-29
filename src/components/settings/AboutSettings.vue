<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref } from "vue";
import { CheckCircle2, ExternalLink, Info, Loader2 } from "lucide-vue-next";
import { checkForUpdates, openExternalUrl } from "../../api/settings";
import type { UpdateInfo } from "../../api/client";
import logoUrl from "../../../assets/logo.svg";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";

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
    <KSectionHeader title="About" description="Version and update status.">
      <template #icon>
        <Info class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <KCard class="flex items-center justify-between gap-4">
      <div class="flex items-center gap-3 min-w-0">
        <img :src="logoUrl" alt="KBox" class="w-11 h-11 rounded-[10px] shrink-0" />
        <div class="min-w-0">
          <div class="text-[15px] font-semibold text-[var(--k-text-primary)]">KBox</div>
          <div class="text-[12px] text-[var(--k-text-muted)]">Version 0.1.0-pre.1</div>
        </div>
      </div>
      <KButton variant="secondary" size="sm" :disabled="checking" @click="onCheck">
        <Loader2 v-if="checking" class="w-3.5 h-3.5 animate-spin" />
        <span>Check for Updates</span>
      </KButton>
    </KCard>

    <div
      v-if="updateInfo && !updateInfo.available"
      class="flex items-center gap-2 text-[12px] text-[var(--k-success)]"
    >
      <CheckCircle2 class="w-4 h-4" />
      <span>You are up to date (v{{ updateInfo.currentVersion }}).</span>
    </div>

    <KCard
      v-if="updateInfo?.available"
      class="flex items-center justify-between gap-3 border-[var(--k-accent-border)] bg-[var(--k-accent-bg)]"
    >
      <span class="text-[13px] text-[var(--k-text-primary)]">
        New version available: <strong>v{{ updateInfo.latestVersion }}</strong>
      </span>
      <KButton variant="primary" size="sm" @click="openExternalUrl(updateInfo.releaseUrl)">
        <ExternalLink class="w-3.5 h-3.5" />
        <span>Download</span>
      </KButton>
    </KCard>

    <div v-if="errorMsg" class="text-[12px] text-[var(--k-text-muted)]">
      {{ errorMsg }}
    </div>

    <KCard class="flex items-center justify-between gap-2">
      <span class="text-[12px] text-[var(--k-text-muted)]">Source code &amp; issues</span>
      <KButton
        variant="ghost"
        size="sm"
        @click="openExternalUrl('https://github.com/klpod221/kbox')"
      >
        <ExternalLink class="w-3.5 h-3.5" />
        <span>GitHub</span>
      </KButton>
    </KCard>
  </div>
</template>
