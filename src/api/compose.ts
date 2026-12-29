// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime, type Draft, type OutgoingEmail } from "./client";

export async function sendEmail(accountId: string, email: OutgoingEmail): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("Sending email requires the KBox desktop app.");
  }
  await invoke("send_email", { accountId, email });
}

export async function saveDraft(draft: Draft): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("save_draft", { draft });
}

export async function listDrafts(accountId: string): Promise<Draft[]> {
  if (!isTauriRuntime()) return [];
  return invoke<Draft[]>("list_drafts", { accountId });
}

export async function deleteDraft(draftId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("delete_draft", { draftId });
}
