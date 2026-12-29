// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { defineStore } from "pinia";
import { ref } from "vue";
import type { Draft, MessageDetail } from "../api/client";
import { getAppSettings, saveAppSettings } from "../api/settings";
import type { KToastItem, KToastKind } from "../components/ui/KToast.vue";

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

interface ToastEntry extends KToastItem {
  onAction?: (() => void) | null;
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
  const startMinimized = ref(false);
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

  const toasts = ref<ToastEntry[]>([]);
  let nextToastId = 1;
  const toastTimers = new Map<number, ReturnType<typeof setTimeout>>();

  function resolveToastKind(opts?: {
    kind?: KToastKind;
    variant?: "default" | "success" | "danger";
  }): KToastKind {
    if (opts?.kind) return opts.kind;
    if (opts?.variant === "success") return "success";
    if (opts?.variant === "danger") return "error";
    return "info";
  }

  function showToast(
    text: string,
    opts?: {
      kind?: KToastKind;
      variant?: "default" | "success" | "danger";
      actionLabel?: string;
      onAction?: () => void;
      durationMs?: number;
    },
  ) {
    const id = nextToastId++;
    const entry: ToastEntry = {
      id,
      kind: resolveToastKind(opts),
      text,
      actionLabel: opts?.actionLabel,
      onAction: opts?.onAction ?? null,
    };
    toasts.value = [...toasts.value.slice(-3), entry];
    const timer = setTimeout(() => {
      dismissToast(id);
    }, opts?.durationMs ?? 3500);
    toastTimers.set(id, timer);
  }

  function dismissToast(id: number) {
    const timer = toastTimers.get(id);
    if (timer) {
      clearTimeout(timer);
      toastTimers.delete(id);
    }
    toasts.value = toasts.value.filter((t) => t.id !== id);
  }

  function triggerToastAction(id: number) {
    const target = toasts.value.find((t) => t.id === id);
    target?.onAction?.();
    dismissToast(id);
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
    startMinimized.value = settings.start_minimized ?? false;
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
      start_minimized: startMinimized.value,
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
    startMinimized,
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
    toasts,
    showToast,
    dismissToast,
    triggerToastAction,
    applyAccent,
    applyTheme,
    openCompose,
    openSettings,
    loadSettings,
    saveSettings,
    toggleTheme,
  };
});
