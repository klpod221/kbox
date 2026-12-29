// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "../api/client";
import { useUiStore } from "../stores/ui";

interface SyncProgress {
  stage: string;
  folder: string | null;
  current: number;
  total: number;
}

export function installSyncEvents(): () => void {
  if (!isTauriRuntime()) {
    return () => {};
  }

  const uiStore = useUiStore();
  let disposed = false;
  let unlisten: UnlistenFn | null = null;

  void listen<SyncProgress>("kbox:sync-progress", (event) => {
    const p = event.payload;
    if (p.total > 0 && p.folder) {
      uiStore.syncStatus = `Syncing ${p.folder} (${p.current}/${p.total})`;
    } else if (p.folder) {
      uiStore.syncStatus = `${p.stage} ${p.folder}...`;
    } else {
      uiStore.syncStatus = p.stage;
    }
  }).then((fn) => {
    if (disposed) {
      fn();
    } else {
      unlisten = fn;
    }
  });

  return () => {
    disposed = true;
    unlisten?.();
  };
}
