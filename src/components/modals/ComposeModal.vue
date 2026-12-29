<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  Clock,
  FileText,
  Loader2,
  Maximize2,
  Minimize2,
  Minus,
  MoreHorizontal,
  Paperclip,
  Send,
  Trash2,
  X,
} from "lucide-vue-next";
import { searchContacts } from "../../api/accounts";
import { listTemplates, scheduleEmail } from "../../api/automation";
import { deleteDraft, saveDraft, sendEmail } from "../../api/compose";
import type { Contact, EmailTemplate, OutgoingAttachment } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KInput from "../ui/KInput.vue";
import KRichEditor from "../ui/KRichEditor.vue";
import KTagInput, { type KTagSuggestion } from "../ui/KTagInput.vue";

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
}>();

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

const viewMode = ref<"docked" | "minimized" | "expanded">("docked");
const draftId = ref("");
const toList = ref<string[]>([]);
const ccList = ref<string[]>([]);
const bccList = ref<string[]>([]);
const showCcBcc = ref(false);
const subject = ref("");
const bodyHtml = ref("");
const bodyText = ref("");
const quotedHtml = ref("");
const quotedText = ref("");
const showQuote = ref(false);
const inReplyTo = ref<string | null>(null);
const references = ref<string | null>(null);
const attachments = ref<OutgoingAttachment[]>([]);
const suggestions = ref<Contact[]>([]);
const templates = ref<EmailTemplate[]>([]);
const showTplMenu = ref(false);
const showScheduleMenu = ref(false);

async function openTemplates() {
  showScheduleMenu.value = false;
  showTplMenu.value = !showTplMenu.value;
  if (showTplMenu.value) {
    templates.value = await listTemplates();
  }
}

function applyTemplate(tpl: EmailTemplate) {
  if (!subject.value.trim() && tpl.subject) {
    subject.value = tpl.subject;
  }
  bodyHtml.value = tpl.body_html || bodyHtml.value;
  bodyText.value = tpl.body_text || bodyText.value;
  showTplMenu.value = false;
}

async function onScheduleSend(hoursFromNow: number, label: string) {
  errorMsg.value = "";
  const accountId = accountsStore.activeAccountId;
  if (!accountId || toList.value.length === 0) {
    errorMsg.value = "At least one recipient is required.";
    return;
  }
  showScheduleMenu.value = false;
  const sendAt = Math.floor(Date.now() / 1000) + hoursFromNow * 3600;
  await scheduleEmail(
    accountId,
    {
      to: toList.value,
      cc: ccList.value,
      bcc: bccList.value,
      subject: subject.value.trim(),
      body_text: `${bodyText.value}${quotedText.value}`,
      body_html: `${bodyHtml.value}${quotedHtml.value}`.trim() || null,
      in_reply_to: inReplyTo.value,
      references: references.value,
      attachments: attachments.value,
    },
    sendAt,
  );
  if (draftId.value) await deleteDraft(draftId.value);
  emit("update:open", false);
  uiStore.showToast(`Scheduled to send ${label}`, { variant: "success" });
}

const contactSuggestions = computed<KTagSuggestion[]>(() =>
  suggestions.value.map((c) => ({
    value: c.email,
    label: c.name || c.email,
    description: c.name ? c.email : undefined,
  })),
);

function isValidEmail(addr: string): boolean {
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(addr);
}

const sending = ref(false);
const draftStatus = ref("");
const errorMsg = ref("");
const fileInput = ref<HTMLInputElement | null>(null);
let autoSaveTimer: ReturnType<typeof setTimeout> | null = null;

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function signatureHtml(): string {
  const rawSig = accountsStore.activeAccount?.signature.trim() ?? "";
  if (!rawSig) return "";
  return `<p><br></p><p>--<br>${escapeHtml(rawSig).replace(/\n/g, "<br>")}</p>`;
}

const headerTitle = computed(() => {
  if (subject.value.trim()) return subject.value.trim();
  const kind = uiStore.composeContext?.kind;
  if (kind === "reply" || kind === "reply_all") return "Reply";
  if (kind === "forward") return "Forward";
  return "New Message";
});

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      if (autoSaveTimer) clearTimeout(autoSaveTimer);
      return;
    }
    viewMode.value = "docked";
    draftId.value = crypto.randomUUID();
    errorMsg.value = "";
    draftStatus.value = "";
    attachments.value = [];
    ccList.value = [];
    bccList.value = [];
    showCcBcc.value = false;
    quotedHtml.value = "";
    quotedText.value = "";
    showQuote.value = false;

    const ctx = uiStore.composeContext;
    if (ctx?.kind === "draft" && ctx.draft) {
      const d = ctx.draft;
      draftId.value = d.id;
      toList.value = [...d.to];
      ccList.value = [...d.cc];
      bccList.value = [...d.bcc];
      showCcBcc.value = d.cc.length > 0 || d.bcc.length > 0;
      subject.value = d.subject;
      bodyText.value = d.body_text;
      bodyHtml.value = d.body_html || (d.body_text ? `<p>${escapeHtml(d.body_text).replace(/\n/g, "<br>")}</p>` : "");
      inReplyTo.value = d.in_reply_to;
      references.value = d.references;
      draftStatus.value = "Draft loaded";
      return;
    }

    const msg = ctx?.message;
    const sig = signatureHtml();

    if (!ctx || ctx.kind === "new" || !msg) {
      toList.value = [];
      subject.value = "";
      bodyHtml.value = sig;
      bodyText.value = accountsStore.activeAccount?.signature.trim() ?? "";
      inReplyTo.value = null;
      references.value = null;
      return;
    }

    const headerMeta =
      ctx.kind === "forward"
        ? `---------- Forwarded message ---------<br>From: ${escapeHtml(msg.from_name || msg.from_addr)} &lt;${escapeHtml(msg.from_addr)}&gt;<br>Date: ${escapeHtml(new Date(msg.date_unix * 1000).toLocaleString())}<br>Subject: ${escapeHtml(msg.subject)}`
        : `On ${escapeHtml(new Date(msg.date_unix * 1000).toLocaleString())}, ${escapeHtml(msg.from_name || msg.from_addr)} &lt;${escapeHtml(msg.from_addr)}&gt; wrote:`;

    const plainQuote = msg.body_text
      .split("\n")
      .map((line) => `> ${line}`)
      .join("\n");
    quotedText.value =
      ctx.kind === "forward"
        ? `\n\n---------- Forwarded message ---------\nFrom: ${msg.from_name || msg.from_addr} <${msg.from_addr}>\nSubject: ${msg.subject}\n\n${msg.body_text}`
        : `\n\nOn ${new Date(msg.date_unix * 1000).toLocaleString()}, ${msg.from_name || msg.from_addr} wrote:\n${plainQuote}`;
    quotedHtml.value = `<div style="margin-top:16px;padding-left:12px;border-left:3px solid #cbd5e1;color:#475569;"><div>${headerMeta}</div><div style="margin-top:8px;">${msg.body_html || escapeHtml(msg.body_text).replace(/\n/g, "<br>")}</div></div>`;

    if (ctx.kind === "reply") {
      toList.value = [msg.from_addr];
      subject.value = msg.subject.startsWith("Re:") ? msg.subject : `Re: ${msg.subject}`;
      inReplyTo.value = msg.message_id_header || null;
      references.value = msg.message_id_header || null;
    } else if (ctx.kind === "reply_all") {
      const me = accountsStore.activeAccount?.email.toLowerCase();
      const others = [
        ...msg.to.map((a) => a.address),
        ...msg.cc.map((a) => a.address),
      ].filter((addr) => addr.toLowerCase() !== me && addr.toLowerCase() !== msg.from_addr.toLowerCase());
      toList.value = [msg.from_addr];
      ccList.value = Array.from(new Set(others));
      showCcBcc.value = ccList.value.length > 0;
      subject.value = msg.subject.startsWith("Re:") ? msg.subject : `Re: ${msg.subject}`;
      inReplyTo.value = msg.message_id_header || null;
      references.value = msg.message_id_header || null;
    } else {
      toList.value = [];
      subject.value = msg.subject.startsWith("Fwd:") ? msg.subject : `Fwd: ${msg.subject}`;
      inReplyTo.value = null;
      references.value = null;
    }

    bodyHtml.value = sig;
    bodyText.value = accountsStore.activeAccount?.signature.trim() ?? "";
  },
);

watch([toList, ccList, bccList, subject, bodyHtml], () => {
  if (!props.open || !accountsStore.activeAccountId) return;
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  autoSaveTimer = setTimeout(async () => {
    const accountId = accountsStore.activeAccountId;
    if (!accountId) return;
    if (toList.value.length === 0 && !subject.value.trim() && !bodyText.value.trim()) return;
    await saveDraft({
      id: draftId.value,
      account_id: accountId,
      to: toList.value,
      cc: ccList.value,
      bcc: bccList.value,
      subject: subject.value,
      body_text: bodyText.value,
      body_html: bodyHtml.value || null,
      in_reply_to: inReplyTo.value,
      references: references.value,
      updated_at_unix: Math.floor(Date.now() / 1000),
    });
    draftStatus.value = "Draft saved";
  }, 1500);
});

async function onSearchContacts(query: string) {
  suggestions.value = await searchContacts(query, 8);
}

async function onPickFiles(event: Event) {
  const input = event.target as HTMLInputElement;
  if (!input.files) return;
  for (const file of Array.from(input.files)) {
    const buffer = await file.arrayBuffer();
    attachments.value.push({
      filename: file.name,
      content_type: file.type || "application/octet-stream",
      data: Array.from(new Uint8Array(buffer)),
    });
  }
  input.value = "";
}

function removeAttachment(index: number) {
  attachments.value.splice(index, 1);
}

async function onDiscard() {
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  if (draftId.value) {
    await deleteDraft(draftId.value);
    await mailStore.loadDrafts();
  }
  emit("update:open", false);
}

async function onSend() {
  errorMsg.value = "";
  const accountId = accountsStore.activeAccountId;
  if (!accountId) {
    errorMsg.value = "Add an email account first.";
    return;
  }
  if (toList.value.length === 0) {
    errorMsg.value = "At least one recipient is required.";
    return;
  }

  const finalHtml = `${bodyHtml.value}${quotedHtml.value}`;
  const finalText = `${bodyText.value}${quotedText.value}`;

  sending.value = true;
  try {
    await sendEmail(accountId, {
      to: toList.value,
      cc: ccList.value,
      bcc: bccList.value,
      subject: subject.value.trim(),
      body_text: finalText,
      body_html: finalHtml.trim() ? finalHtml : null,
      in_reply_to: inReplyTo.value,
      references: references.value,
      attachments: attachments.value,
    });
    if (autoSaveTimer) clearTimeout(autoSaveTimer);
    if (draftId.value) await deleteDraft(draftId.value);
    emit("update:open", false);
    uiStore.showToast("Message sent", { variant: "success" });
    await mailStore.loadDrafts();
    await mailStore.loadMessages();
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    sending.value = false;
  }
}
</script>

<template>
  <template v-if="props.open">
    <!-- Backdrop only when expanded -->
    <div
      v-if="viewMode === 'expanded'"
      class="fixed inset-0 z-40 bg-black/50"
      @click="viewMode = 'docked'"
    />

    <div
      class="fixed z-50 flex flex-col bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] rounded-[var(--k-radius-lg)] overflow-hidden transition-all"
      :class="
        viewMode === 'expanded'
          ? 'top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[860px] max-w-[calc(100vw-32px)] h-[82vh]'
          : viewMode === 'minimized'
            ? 'bottom-0 right-4 w-[280px] h-[40px] rounded-b-none'
            : 'bottom-0 right-4 w-[640px] max-w-[calc(100vw-16px)] h-[540px] max-h-[calc(100vh-36px)] rounded-b-none'
      "
    >
      <!-- Header -->
      <div
        class="h-[40px] shrink-0 px-3 flex items-center justify-between gap-2 bg-[var(--k-bg-tertiary)] border-b border-[var(--k-border-subtle)] cursor-pointer select-none"
        @click="viewMode === 'minimized' ? (viewMode = 'docked') : undefined"
      >
        <span class="text-[13px] font-semibold text-[var(--k-text-primary)] truncate">
          {{ headerTitle }}
        </span>
        <div class="flex items-center gap-0.5 shrink-0" @click.stop>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
            :title="viewMode === 'minimized' ? 'Restore' : 'Minimize'"
            @click="viewMode = viewMode === 'minimized' ? 'docked' : 'minimized'"
          >
            <Minus class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
            :title="viewMode === 'expanded' ? 'Exit full view' : 'Expand'"
            @click="viewMode = viewMode === 'expanded' ? 'docked' : 'expanded'"
          >
            <Minimize2 v-if="viewMode === 'expanded'" class="w-3.5 h-3.5" />
            <Maximize2 v-else class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
            title="Close (draft saved)"
            @click="emit('update:open', false)"
          >
            <X class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Body -->
      <template v-if="viewMode !== 'minimized'">
        <div class="flex-1 min-h-0 flex flex-col gap-2 p-3 overflow-y-auto">
          <div class="flex items-center justify-between text-[11px] text-[var(--k-text-muted)]">
            <span class="truncate">
              From: <strong class="font-medium text-[var(--k-text-secondary)]">{{ accountsStore.activeAccount?.email ?? "No account" }}</strong>
            </span>
            <button
              type="button"
              class="text-[var(--k-accent)] cursor-pointer hover:underline shrink-0"
              @click="showCcBcc = !showCcBcc"
            >
              {{ showCcBcc ? "Hide Cc/Bcc" : "Cc / Bcc" }}
            </button>
          </div>

          <KTagInput
            v-model="toList"
            label="To"
            placeholder="recipient@example.com"
            :suggestions="contactSuggestions"
            :validate="isValidEmail"
            @search="onSearchContacts"
          />

          <KTagInput
            v-if="showCcBcc"
            v-model="ccList"
            label="Cc"
            placeholder="cc@example.com"
            :suggestions="contactSuggestions"
            :validate="isValidEmail"
            @search="onSearchContacts"
          />

          <KTagInput
            v-if="showCcBcc"
            v-model="bccList"
            label="Bcc"
            placeholder="bcc@example.com"
            :suggestions="contactSuggestions"
            :validate="isValidEmail"
            @search="onSearchContacts"
          />

          <KInput v-model="subject" placeholder="Subject" />

          <KRichEditor
            v-model="bodyHtml"
            :min-height="viewMode === 'expanded' ? '260px' : '160px'"
            placeholder="Write your message..."
            @update:text="bodyText = $event"
            @submit="onSend"
          />

          <div v-if="quotedHtml" class="flex flex-col gap-1.5">
            <button
              type="button"
              class="self-start inline-flex items-center gap-1 px-2 py-0.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[var(--k-text-muted)] hover:text-[var(--k-text-primary)] cursor-pointer"
              :title="showQuote ? 'Hide quoted text' : 'Show quoted text'"
              @click="showQuote = !showQuote"
            >
              <MoreHorizontal class="w-3.5 h-3.5" />
            </button>
            <div
              v-if="showQuote"
              class="max-h-[140px] overflow-y-auto p-2.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-primary)] border border-[var(--k-border-subtle)] text-[12px] text-[var(--k-text-muted)] whitespace-pre-wrap"
            >{{ quotedText.trim() }}</div>
          </div>

          <div v-if="attachments.length > 0" class="flex flex-wrap gap-1.5">
            <div
              v-for="(att, idx) in attachments"
              :key="`${att.filename}-${idx}`"
              class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[12px]"
            >
              <Paperclip class="w-3.5 h-3.5 text-[var(--k-text-dim)]" />
              <span class="truncate max-w-[180px]">{{ att.filename }}</span>
              <button
                type="button"
                class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-danger-solid)]"
                @click="removeAttachment(idx)"
              >
                <X class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>

          <input ref="fileInput" type="file" multiple class="hidden" @change="onPickFiles" />

          <div v-if="errorMsg" class="text-[12px] text-[var(--k-danger-solid)]">
            {{ errorMsg }}
          </div>
        </div>

        <!-- Footer -->
        <div
          class="px-3 py-2 border-t border-[var(--k-border-subtle)] bg-[var(--k-bg-tertiary)] flex items-center justify-between gap-2 shrink-0"
        >
          <div class="flex items-center gap-2 relative">
            <KButton variant="ghost" size="sm" @click="fileInput?.click()">
              <Paperclip class="w-3.5 h-3.5" />
              <span>Attach</span>
            </KButton>
            <KButton variant="ghost" size="sm" title="Insert template" @click="openTemplates">
              <FileText class="w-3.5 h-3.5" />
            </KButton>
            <div
              v-if="showTplMenu"
              class="absolute left-0 bottom-full mb-1 z-[80] w-[220px] p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] flex flex-col max-h-[200px] overflow-y-auto"
            >
              <span
                v-if="templates.length === 0"
                class="px-2.5 py-2 text-[11px] text-[var(--k-text-dim)]"
              >
                No templates yet
              </span>
              <button
                v-for="tpl in templates"
                :key="tpl.id"
                type="button"
                class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer truncate"
                @click="applyTemplate(tpl)"
              >
                {{ tpl.name }}
              </button>
            </div>
            <span v-if="draftStatus" class="text-[11px] text-[var(--k-text-dim)]">
              {{ draftStatus }}
            </span>
          </div>
          <div class="flex items-center gap-1.5 relative">
            <KButton variant="ghost" size="sm" :disabled="sending" @click="onDiscard">
              <Trash2 class="w-3.5 h-3.5" />
              <span>Discard</span>
            </KButton>
            <KButton
              variant="secondary"
              size="sm"
              :disabled="sending"
              title="Schedule send"
              @click="showTplMenu = false; showScheduleMenu = !showScheduleMenu"
            >
              <Clock class="w-3.5 h-3.5" />
            </KButton>
            <div
              v-if="showScheduleMenu"
              class="absolute right-0 bottom-full mb-1 z-[80] w-[160px] p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] flex flex-col"
            >
              <button
                type="button"
                class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
                @click="onScheduleSend(1, 'in 1 hour')"
              >
                In 1 hour
              </button>
              <button
                type="button"
                class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
                @click="onScheduleSend(24, 'tomorrow')"
              >
                Tomorrow
              </button>
              <button
                type="button"
                class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
                @click="onScheduleSend(48, 'in 2 days')"
              >
                In 2 days
              </button>
            </div>
            <KButton variant="primary" size="sm" :disabled="sending" @click="onSend">
              <Loader2 v-if="sending" class="w-3.5 h-3.5 animate-spin" />
              <Send v-else class="w-3.5 h-3.5" />
              <span>Send</span>
            </KButton>
          </div>
        </div>
      </template>
    </div>
  </template>
</template>
