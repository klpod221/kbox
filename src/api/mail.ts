// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import {
  isTauriRuntime,
  type DownloadAttachmentResult,
  type MessageDetail,
  type MessageSummary,
  type SanitizedHtml,
  type SearchQuery,
} from "./client";

export async function listMessages(
  folderId: string,
  limit = 100,
  offset = 0,
): Promise<MessageSummary[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MessageSummary[]>("list_messages", { folderId, limit, offset });
}

export async function getMessage(messageId: string): Promise<MessageDetail | null> {
  if (!isTauriRuntime()) return null;
  return invoke<MessageDetail | null>("get_message", { messageId });
}

export async function fetchMessageBody(messageId: string): Promise<MessageDetail | null> {
  if (!isTauriRuntime()) return null;
  return invoke<MessageDetail | null>("fetch_message_body", { messageId });
}

export async function searchMessages(query: SearchQuery): Promise<MessageSummary[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MessageSummary[]>("search_messages", { query });
}

export async function setMessageFlags(
  messageIds: string[],
  isRead: boolean | null,
  isStarred: boolean | null,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("set_message_flags", { messageIds, isRead, isStarred });
}

export async function sanitizeHtml(
  rawHtml: string,
  allowRemoteImages: boolean,
): Promise<SanitizedHtml> {
  if (!isTauriRuntime()) {
    return { html: rawHtml, has_remote_images: false };
  }
  return invoke<SanitizedHtml>("sanitize_html", { rawHtml, allowRemoteImages });
}

export async function deleteMessages(messageIds: string[]): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("delete_messages", { messageIds });
}

export async function moveMessages(
  messageIds: string[],
  targetFolderId: string,
): Promise<void> {
  if (!isTauriRuntime()) return;
  await invoke("move_messages", { messageIds, targetFolderId });
}

export async function downloadAttachment(
  messageId: string,
  attachmentId: string,
  allowDangerous = false,
): Promise<DownloadAttachmentResult> {
  if (!isTauriRuntime()) {
    throw new Error("Downloading attachments requires the KBox desktop app.");
  }
  return invoke<DownloadAttachmentResult>("download_attachment", {
    messageId,
    attachmentId,
    allowDangerous,
  });
}

export async function markFolderAllRead(folderId: string): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("mark_folder_all_read", { folderId });
}

export async function emptyFolder(folderId: string): Promise<number> {
  if (!isTauriRuntime()) return 0;
  return invoke<number>("empty_folder", { folderId });
}
