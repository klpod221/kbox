// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { ref } from "vue";
import type { Draft, MessageDetail } from "../api/client";
import { getAppSettings, saveAppSettings } from "../api/settings";

export type ActiveModal = "add_account" | "compose" | "settings" | null;
export type SettingsTab =
  | "appearance"
  | "general"
  | "accounts"
  | "credentials"
  | "automation"
  | "shortcuts"
  | "about";

export interface ComposeContext {
  kind: "new" | "reply" | "reply_all" | "forward" | "draft";
  message?: MessageDetail;
  draft?: Draft;
}

export interface ToastState {
  open: boolean;
  message: string;
  variant: "default" | "success" | "danger";
  actionLabel: string;
  onAction: (() => void) | null;
}

export const useUiStore = defineStore("ui", () => {
  const theme = ref<"dark" | "light">("dark");
  const accentHex = ref("");
  const syncIntervalSecs = ref(60);
  const syncWindowDays = ref(90);
  const remoteImagesPolicy = ref<"block" | "allow">("block");
  const closeToTray = ref(true);
  const notificationsEnabled = ref(true);
  const conversationView = ref(true);
  const launchAtStartup = ref(false);
  const gmailClientId = ref("");
  const gmailClientSecret = ref("");
  const outlookClientId = ref("");
  const outlookClientSecret = ref("");
  const activeModal = ref<ActiveModal>(null);
  const settingsTab = ref<SettingsTab>("appearance");
  const composeContext = ref<ComposeContext | null>(null);

  const folderWidth = ref(228);
  const listWidth = ref(330);
  const drawerOpen = ref(false);

  const searchQuery = ref("");
  const filterUnread = ref(false);
  const filterStarred = ref(false);
  const filterAttachments = ref(false);

  const syncing = ref(false);
  const syncStatus = ref("Idle");
  const syncError = ref("");

  const toast = ref<ToastState>({
    open: false,
    message: "",
    variant: "default",
    actionLabel: "",
    onAction: null,
  });
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  function showToast(
    message: string,
    opts?: {
      variant?: "default" | "success" | "danger";
      actionLabel?: string;
      onAction?: () => void;
      durationMs?: number;
    },
  ) {
    if (toastTimer) clearTimeout(toastTimer);
    toast.value = {
      open: true,
      message,
      variant: opts?.variant ?? "default",
      actionLabel: opts?.actionLabel ?? "",
      onAction: opts?.onAction ?? null,
    };
    toastTimer = setTimeout(() => {
      dismissToast();
    }, opts?.durationMs ?? 3500);
  }

  function dismissToast() {
    if (toastTimer) {
      clearTimeout(toastTimer);
      toastTimer = null;
    }
    toast.value.open = false;
  }

  function applyAccent(hex: string) {
    accentHex.value = hex;
    const root = document.documentElement;
    if (hex.trim()) {
      root.style.setProperty("--k-accent", hex.trim());
      root.style.setProperty("--k-accent-hover", hex.trim());
    } else {
      root.style.removeProperty("--k-accent");
      root.style.removeProperty("--k-accent-hover");
    }
  }

  function applyTheme(next: "dark" | "light") {
    theme.value = next;
    document.documentElement.dataset.theme = next;
  }

  function openCompose(ctx: ComposeContext = { kind: "new" }) {
    composeContext.value = ctx;
    activeModal.value = "compose";
  }

  function openSettings(tab: SettingsTab = "appearance") {
    settingsTab.value = tab;
    activeModal.value = "settings";
  }

  async function loadSettings() {
    const settings = await getAppSettings();
    applyTheme(settings.theme === "light" ? "light" : "dark");
    applyAccent(settings.accent_hex ?? "");
    syncIntervalSecs.value = settings.sync_interval_secs;
    syncWindowDays.value = settings.sync_window_days ?? 90;
    remoteImagesPolicy.value =
      settings.remote_images_policy === "allow" ? "allow" : "block";
    closeToTray.value = settings.close_to_tray;
    notificationsEnabled.value = settings.notifications_enabled;
    conversationView.value = settings.conversation_view ?? true;
    launchAtStartup.value = settings.launch_at_startup ?? false;
    gmailClientId.value = settings.gmail_client_id;
    gmailClientSecret.value = settings.gmail_client_secret;
    outlookClientId.value = settings.outlook_client_id;
    outlookClientSecret.value = settings.outlook_client_secret;
  }

  async function saveSettings() {
    await saveAppSettings({
      theme: theme.value,
      accent_hex: accentHex.value,
      sync_interval_secs: syncIntervalSecs.value,
      sync_window_days: syncWindowDays.value,
      remote_images_policy: remoteImagesPolicy.value,
      close_to_tray: closeToTray.value,
      notifications_enabled: notificationsEnabled.value,
      conversation_view: conversationView.value,
      launch_at_startup: launchAtStartup.value,
      gmail_client_id: gmailClientId.value,
      gmail_client_secret: gmailClientSecret.value,
      outlook_client_id: outlookClientId.value,
      outlook_client_secret: outlookClientSecret.value,
    });
  }

  async function toggleTheme() {
    applyTheme(theme.value === "dark" ? "light" : "dark");
    await saveSettings();
  }

  return {
    theme,
    accentHex,
    syncIntervalSecs,
    syncWindowDays,
    remoteImagesPolicy,
    closeToTray,
    notificationsEnabled,
    conversationView,
    launchAtStartup,
    gmailClientId,
    gmailClientSecret,
    outlookClientId,
    outlookClientSecret,
    activeModal,
    settingsTab,
    composeContext,
    folderWidth,
    listWidth,
    drawerOpen,
    searchQuery,
    filterUnread,
    filterStarred,
    filterAttachments,
    syncing,
    syncStatus,
    syncError,
    toast,
    showToast,
    dismissToast,
    applyAccent,
    applyTheme,
    openCompose,
    openSettings,
    loadSettings,
    saveSettings,
    toggleTheme,
  };
});
