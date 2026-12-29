// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime, type AppSettings, type UpdateInfo } from "./client";

export async function getAppSettings(): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    return {
      theme: "dark",
      accent_hex: "",
      sync_interval_secs: 60,
      sync_window_days: 90,
      remote_images_policy: "block",
      close_to_tray: true,
      notifications_enabled: true,
      conversation_view: true,
      launch_at_startup: false,
      start_minimized: false,
      gmail_client_id: "",
      gmail_client_secret: "",
      outlook_client_id: "",
      outlook_client_secret: "",
    };
  }
  return invoke<AppSettings>("get_app_settings");
}

export async function saveAppSettings(settings: AppSettings): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("save_app_settings", { settings });
}

export async function checkForUpdates(): Promise<UpdateInfo> {
  if (!isTauriRuntime()) {
    throw new Error("Update check requires the KBox desktop app.");
  }
  return invoke<UpdateInfo>("check_for_updates");
}

export async function openExternalUrl(url: string): Promise<void> {
  if (!isTauriRuntime()) {
    window.open(url, "_blank", "noopener,noreferrer");
    return;
  }
  await invoke("open_external_url", { url });
}

export async function sendTestNotification(): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("OS notifications require the KBox desktop app.");
  }
  await invoke("send_test_notification");
}
