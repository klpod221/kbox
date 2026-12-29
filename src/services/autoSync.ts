// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { watch } from "vue";
import { useAccountsStore } from "../stores/accounts";
import { useMailStore } from "../stores/mail";
import { useUiStore } from "../stores/ui";

export function installAutoSync(): () => void {
  const uiStore = useUiStore();
  const accountsStore = useAccountsStore();
  const mailStore = useMailStore();

  let timer: ReturnType<typeof setInterval> | null = null;

  const stop = () => {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
  };

  const start = (intervalSecs: number) => {
    stop();
    if (intervalSecs <= 0) return;
    timer = setInterval(async () => {
      if (uiStore.syncing || !accountsStore.activeAccountId) return;
      await accountsStore.syncActiveAccount();
      await mailStore.loadMessages();
    }, intervalSecs * 1000);
  };

  const stopWatch = watch(
    () => uiStore.syncIntervalSecs,
    (secs) => start(secs),
    { immediate: true },
  );

  return () => {
    stopWatch();
    stop();
  };
}
