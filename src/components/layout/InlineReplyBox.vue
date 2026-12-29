<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  ExternalLink,
  Loader2,
  MoreHorizontal,
  Paperclip,
  Send,
  Trash2,
  X,
} from "lucide-vue-next";
import { searchContacts } from "../../api/accounts";
import { sendEmail } from "../../api/compose";
import type { Contact, MessageDetail, OutgoingAttachment } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KInput from "../ui/KInput.vue";
import KRichEditor from "../ui/KRichEditor.vue";
import KTagInput, { type KTagSuggestion } from "../ui/KTagInput.vue";

const props = defineProps<{
  mode: "reply" | "reply_all" | "forward";
  message: MessageDetail;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "sent"): void;
}>();

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

const toList = ref<string[]>([]);
const ccList = ref<string[]>([]);
const bccList = ref<string[]>([]);
const showCcBcc = ref(false);
const subject = ref("");
const bodyHtml = ref("");
const bodyText = ref("");
const showQuote = ref(false);
const attachments = ref<OutgoingAttachment[]>([]);
const suggestions = ref<Contact[]>([]);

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
const errorMsg = ref("");
const fileInput = ref<HTMLInputElement | null>(null);

function escapeHtml(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

const quotedText = computed(() => {
  const m = props.message;
  if (props.mode === "forward") {
    return `\n\n---------- Forwarded message ---------\nFrom: ${m.from_name || m.from_addr} <${m.from_addr}>\nDate: ${new Date(m.date_unix * 1000).toLocaleString()}\nSubject: ${m.subject}\n\n${m.body_text}`;
  }
  const lines = m.body_text
    .split("\n")
    .map((l) => `> ${l}`)
    .join("\n");
  return `\n\nOn ${new Date(m.date_unix * 1000).toLocaleString()}, ${m.from_name || m.from_addr} wrote:\n${lines}`;
});

const quotedHtml = computed(() => {
  const m = props.message;
  const header =
    props.mode === "forward"
      ? `---------- Forwarded message ---------<br>From: ${escapeHtml(m.from_name || m.from_addr)} &lt;${escapeHtml(m.from_addr)}&gt;<br>Subject: ${escapeHtml(m.subject)}`
      : `On ${escapeHtml(new Date(m.date_unix * 1000).toLocaleString())}, ${escapeHtml(m.from_name || m.from_addr)} &lt;${escapeHtml(m.from_addr)}&gt; wrote:`;
  const inner = m.body_html || escapeHtml(m.body_text).replace(/\n/g, "<br>");
  return `<div style="margin-top:16px;padding-left:12px;border-left:3px solid #cbd5e1;color:#475569;"><div>${header}</div><div style="margin-top:8px;">${inner}</div></div>`;
});

watch(
  [() => props.mode, () => props.message.id],
  () => {
    const m = props.message;
    const rawSig = accountsStore.activeAccount?.signature.trim() ?? "";
    const sigHtml = rawSig ? `<p><br></p><p>--<br>${escapeHtml(rawSig).replace(/\n/g, "<br>")}</p>` : "";
    bodyHtml.value = sigHtml;
    bodyText.value = rawSig;
    attachments.value = [];
    errorMsg.value = "";
    bccList.value = [];
    showQuote.value = false;

    if (props.mode === "reply") {
      toList.value = [m.from_addr];
      ccList.value = [];
      showCcBcc.value = false;
      subject.value = m.subject.startsWith("Re:") ? m.subject : `Re: ${m.subject}`;
    } else if (props.mode === "reply_all") {
      const me = accountsStore.activeAccount?.email.toLowerCase();
      const others = [...m.to.map((a) => a.address), ...m.cc.map((a) => a.address)].filter(
        (addr) => addr.toLowerCase() !== me && addr.toLowerCase() !== m.from_addr.toLowerCase(),
      );
      toList.value = [m.from_addr];
      ccList.value = Array.from(new Set(others));
      showCcBcc.value = ccList.value.length > 0;
      subject.value = m.subject.startsWith("Re:") ? m.subject : `Re: ${m.subject}`;
    } else {
      toList.value = [];
      ccList.value = [];
      showCcBcc.value = false;
      subject.value = m.subject.startsWith("Fwd:") ? m.subject : `Fwd: ${m.subject}`;
    }
  },
  { immediate: true },
);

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

function removeAttachment(idx: number) {
  attachments.value.splice(idx, 1);
}

function popOut() {
  uiStore.openCompose({ kind: props.mode, message: props.message });
  emit("close");
}

async function onSend() {
  errorMsg.value = "";
  const accountId = accountsStore.activeAccountId;
  if (!accountId) return;
  if (toList.value.length === 0) {
    errorMsg.value = "At least one recipient is required.";
    return;
  }

  sending.value = true;
  try {
    await sendEmail(accountId, {
      to: toList.value,
      cc: ccList.value,
      bcc: bccList.value,
      subject: subject.value.trim(),
      body_text: `${bodyText.value}${quotedText.value}`,
      body_html: `${bodyHtml.value}${quotedHtml.value}`,
      in_reply_to: props.mode === "forward" ? null : props.message.message_id_header || null,
      references: props.mode === "forward" ? null : props.message.message_id_header || null,
      attachments: attachments.value,
    });
    await mailStore.loadMessages();
    uiStore.showToast("Message sent", { variant: "success" });
    emit("sent");
    emit("close");
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    sending.value = false;
  }
}
</script>

<template>
  <div
    class="border-t border-[var(--k-border-strong)] bg-[var(--k-bg-secondary)] p-3 flex flex-col gap-2 shrink-0 max-h-[380px] overflow-y-auto"
  >
    <div class="flex items-center justify-between gap-2 text-[12px]">
      <span class="font-medium text-[var(--k-text-primary)]">
        {{ props.mode === "forward" ? "Forward" : props.mode === "reply_all" ? "Reply All" : "Reply" }}
      </span>
      <div class="flex items-center gap-2">
        <button
          type="button"
          class="text-[11px] text-[var(--k-accent)] hover:underline cursor-pointer"
          @click="showCcBcc = !showCcBcc"
        >
          {{ showCcBcc ? "Hide Cc/Bcc" : "Cc / Bcc" }}
        </button>
        <button
          type="button"
          class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
          title="Pop out composer"
          @click="popOut"
        >
          <ExternalLink class="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          class="w-6 h-6 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] cursor-pointer"
          title="Close"
          @click="emit('close')"
        >
          <X class="w-3.5 h-3.5" />
        </button>
      </div>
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
      :suggestions="contactSuggestions"
      :validate="isValidEmail"
      @search="onSearchContacts"
    />
    <KTagInput
      v-if="showCcBcc"
      v-model="bccList"
      label="Bcc"
      :suggestions="contactSuggestions"
      :validate="isValidEmail"
      @search="onSearchContacts"
    />
    <KInput v-if="props.mode === 'forward'" v-model="subject" placeholder="Subject" />

    <KRichEditor
      v-model="bodyHtml"
      compact
      min-height="110px"
      placeholder="Write your reply..."
      @update:text="bodyText = $event"
      @submit="onSend"
    />

    <div class="flex flex-col gap-1">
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
        class="max-h-[110px] overflow-y-auto p-2 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-primary)] border border-[var(--k-border-subtle)] text-[11px] text-[var(--k-text-muted)] whitespace-pre-wrap"
      >{{ quotedText.trim() }}</div>
    </div>

    <div v-if="attachments.length > 0" class="flex flex-wrap gap-1.5">
      <div
        v-for="(att, idx) in attachments"
        :key="`${att.filename}-${idx}`"
        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[11px]"
      >
        <Paperclip class="w-3 h-3 text-[var(--k-text-dim)]" />
        <span class="truncate max-w-[160px]">{{ att.filename }}</span>
        <button
          type="button"
          class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-danger-solid)]"
          @click="removeAttachment(idx)"
        >
          <X class="w-3 h-3" />
        </button>
      </div>
    </div>

    <input ref="fileInput" type="file" multiple class="hidden" @change="onPickFiles" />

    <div v-if="errorMsg" class="text-[12px] text-[var(--k-danger-solid)]">
      {{ errorMsg }}
    </div>

    <div class="flex items-center justify-between pt-1">
      <KButton variant="ghost" size="sm" @click="fileInput?.click()">
        <Paperclip class="w-3.5 h-3.5" />
        <span>Attach</span>
      </KButton>
      <div class="flex items-center gap-1.5">
        <KButton variant="ghost" size="sm" :disabled="sending" @click="emit('close')">
          <Trash2 class="w-3.5 h-3.5" />
          <span>Discard</span>
        </KButton>
        <KButton variant="primary" size="sm" :disabled="sending" @click="onSend">
          <Loader2 v-if="sending" class="w-3.5 h-3.5 animate-spin" />
          <Send v-else class="w-3.5 h-3.5" />
          <span>Send</span>
        </KButton>
      </div>
    </div>
  </div>
</template>
