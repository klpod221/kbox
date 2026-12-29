// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

import { invoke } from "@tauri-apps/api/core";
import {
  isTauriRuntime,
  type EmailTemplate,
  type MailRule,
  type MessageDetail,
  type OutgoingEmail,
  type ScheduledEmail,
} from "./client";

export async function listTemplates(): Promise<EmailTemplate[]> {
  if (!isTauriRuntime()) return [];
  return invoke<EmailTemplate[]>("list_templates");
}

export async function saveTemplate(input: {
  id?: string | null;
  name: string;
  subject: string;
  body_html: string;
  body_text: string;
}): Promise<EmailTemplate> {
  return invoke<EmailTemplate>("save_template", {
    id: input.id ?? null,
    name: input.name,
    subject: input.subject,
    bodyHtml: input.body_html,
    bodyText: input.body_text,
  });
}

export async function deleteTemplate(id: string): Promise<void> {
  await invoke("delete_template", { id });
}

export async function listRules(): Promise<MailRule[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MailRule[]>("list_rules");
}

export async function saveRule(input: {
  id?: string | null;
  name: string;
  enabled: boolean;
  match_field: string;
  match_value: string;
  action_kind: string;
}): Promise<MailRule> {
  return invoke<MailRule>("save_rule", {
    id: input.id ?? null,
    name: input.name,
    enabled: input.enabled,
    matchField: input.match_field,
    matchValue: input.match_value,
    actionKind: input.action_kind,
  });
}

export async function deleteRule(id: string): Promise<void> {
  await invoke("delete_rule", { id });
}

export async function scheduleEmail(
  accountId: string,
  email: OutgoingEmail,
  sendAtUnix: number,
): Promise<ScheduledEmail> {
  return invoke<ScheduledEmail>("schedule_email", {
    accountId,
    email,
    sendAtUnix,
  });
}

export async function listScheduledEmails(): Promise<ScheduledEmail[]> {
  if (!isTauriRuntime()) return [];
  return invoke<ScheduledEmail[]>("list_scheduled_emails");
}

export async function cancelScheduledEmail(id: string): Promise<void> {
  await invoke("cancel_scheduled_email", { id });
}

export async function snoozeMessage(
  messageId: string,
  wakeAtUnix: number,
): Promise<void> {
  await invoke("snooze_message", { messageId, wakeAtUnix });
}

export async function listThreadMessages(
  accountId: string,
  threadId: string,
): Promise<MessageDetail[]> {
  if (!isTauriRuntime()) return [];
  return invoke<MessageDetail[]>("list_thread_messages", { accountId, threadId });
}
