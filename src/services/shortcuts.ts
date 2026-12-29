// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { useMailStore } from "../stores/mail";
import { useUiStore } from "../stores/ui";

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  return (
    tag === "INPUT" ||
    tag === "TEXTAREA" ||
    tag === "SELECT" ||
    target.isContentEditable
  );
}

export function installShortcuts(): () => void {
  const handler = (event: KeyboardEvent) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (isTypingTarget(event.target)) return;

    const uiStore = useUiStore();
    if (uiStore.activeModal !== null) return;

    const mailStore = useMailStore();

    switch (event.key) {
      case "j":
        event.preventDefault();
        void mailStore.selectNext();
        break;
      case "k":
        event.preventDefault();
        void mailStore.selectPrev();
        break;
      case "c":
        event.preventDefault();
        uiStore.openCompose({ kind: "new" });
        break;
      case "r":
        if (mailStore.selectedMessage) {
          event.preventDefault();
          uiStore.openCompose({ kind: "reply", message: mailStore.selectedMessage });
        }
        break;
      case "a":
        if (mailStore.selectedMessage) {
          event.preventDefault();
          uiStore.openCompose({ kind: "reply_all", message: mailStore.selectedMessage });
        }
        break;
      case "e": {
        const ids =
          mailStore.selectedIds.length > 0
            ? [...mailStore.selectedIds]
            : mailStore.selectedMessageId
              ? [mailStore.selectedMessageId]
              : [];
        if (ids.length > 0) {
          event.preventDefault();
          void mailStore.archiveMessagesAction(ids);
        }
        break;
      }
      case "#": {
        const ids =
          mailStore.selectedIds.length > 0
            ? [...mailStore.selectedIds]
            : mailStore.selectedMessageId
              ? [mailStore.selectedMessageId]
              : [];
        if (ids.length > 0) {
          event.preventDefault();
          void mailStore.deleteMessagesAction(ids);
        }
        break;
      }
      case "/": {
        event.preventDefault();
        document.getElementById("kbox-search-input")?.focus();
        break;
      }
    }
  };

  window.addEventListener("keydown", handler);
  return () => window.removeEventListener("keydown", handler);
}
