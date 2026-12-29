// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { ref } from "vue";
import type { MessageDetail } from "../api/client";
import { getAppSettings, saveAppSettings } from "../api/settings";

export type ActiveModal = "add_account" | "compose" | "settings" | null;

export interface ComposeContext {
  kind: "new" | "reply" | "reply_all" | "forward";
  message?: MessageDetail;
}

export const useUiStore = defineStore("ui", () => {
  const theme = ref<"dark" | "light">("dark");
  const syncIntervalSecs = ref(180);
  const remoteImagesPolicy = ref<"block" | "allow">("block");
  const gmailClientId = ref("");
  const outlookClientId = ref("");
  const activeModal = ref<ActiveModal>(null);
  const composeContext = ref<ComposeContext | null>(null);

  const folderWidth = ref(216);
  const listWidth = ref(340);

  const searchQuery = ref("");
  const filterUnread = ref(false);
  const filterStarred = ref(false);
  const filterAttachments = ref(false);

  const syncing = ref(false);
  const syncStatus = ref("Idle");
  const syncError = ref("");

  function applyTheme(next: "dark" | "light") {
    theme.value = next;
    document.documentElement.dataset.theme = next;
  }

  function openCompose(ctx: ComposeContext = { kind: "new" }) {
    composeContext.value = ctx;
    activeModal.value = "compose";
  }

  async function loadSettings() {
    const settings = await getAppSettings();
    applyTheme(settings.theme === "light" ? "light" : "dark");
    syncIntervalSecs.value = settings.sync_interval_secs;
    remoteImagesPolicy.value =
      settings.remote_images_policy === "allow" ? "allow" : "block";
    gmailClientId.value = settings.gmail_client_id;
    outlookClientId.value = settings.outlook_client_id;
  }

  async function saveSettings() {
    await saveAppSettings({
      theme: theme.value,
      sync_interval_secs: syncIntervalSecs.value,
      remote_images_policy: remoteImagesPolicy.value,
      gmail_client_id: gmailClientId.value,
      outlook_client_id: outlookClientId.value,
    });
  }

  async function toggleTheme() {
    applyTheme(theme.value === "dark" ? "light" : "dark");
    await saveSettings();
  }

  return {
    theme,
    syncIntervalSecs,
    remoteImagesPolicy,
    gmailClientId,
    outlookClientId,
    activeModal,
    composeContext,
    folderWidth,
    listWidth,
    searchQuery,
    filterUnread,
    filterStarred,
    filterAttachments,
    syncing,
    syncStatus,
    syncError,
    applyTheme,
    openCompose,
    loadSettings,
    saveSettings,
    toggleTheme,
  };
});
