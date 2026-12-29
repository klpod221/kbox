<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref, watch } from "vue";
import { Loader2, Paperclip, Send, Trash2, X } from "lucide-vue-next";
import { deleteDraft, saveDraft, sendEmail } from "../../api/compose";
import type { OutgoingAttachment } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";
import KInput from "../ui/KInput.vue";
import KModal from "../ui/KModal.vue";

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
}>();

const accountsStore = useAccountsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

const draftId = ref("");
const toField = ref("");
const ccField = ref("");
const bccField = ref("");
const showCcBcc = ref(false);
const subject = ref("");
const bodyText = ref("");
const inReplyTo = ref<string | null>(null);
const references = ref<string | null>(null);
const attachments = ref<OutgoingAttachment[]>([]);

const sending = ref(false);
const draftStatus = ref("");
const errorMsg = ref("");
const fileInput = ref<HTMLInputElement | null>(null);
let autoSaveTimer: ReturnType<typeof setTimeout> | null = null;

function parseAddressList(raw: string): string[] {
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
}

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) {
      if (autoSaveTimer) clearTimeout(autoSaveTimer);
      return;
    }
    draftId.value = crypto.randomUUID();
    errorMsg.value = "";
    draftStatus.value = "";
    attachments.value = [];
    ccField.value = "";
    bccField.value = "";
    showCcBcc.value = false;

    const ctx = uiStore.composeContext;
    const msg = ctx?.message;
    const rawSig = accountsStore.activeAccount?.signature.trim() ?? "";
    const sigBlock = rawSig ? `\n\n--\n${rawSig}` : "";
    if (!ctx || ctx.kind === "new" || !msg) {
      toField.value = "";
      subject.value = "";
      bodyText.value = sigBlock;
      inReplyTo.value = null;
      references.value = null;
      return;
    }

    const quoted = msg.body_text
      .split("\n")
      .map((line) => `> ${line}`)
      .join("\n");

    if (ctx.kind === "reply") {
      toField.value = msg.from_addr;
      subject.value = msg.subject.startsWith("Re:") ? msg.subject : `Re: ${msg.subject}`;
      bodyText.value = `${sigBlock}\n\nOn ${new Date(msg.date_unix * 1000).toLocaleString()}, ${msg.from_name || msg.from_addr} wrote:\n${quoted}`;
      inReplyTo.value = msg.message_id_header || null;
      references.value = msg.message_id_header || null;
    } else if (ctx.kind === "reply_all") {
      const others = msg.to
        .map((a) => a.address)
        .filter((addr) => addr !== accountsStore.activeAccount?.email);
      toField.value = msg.from_addr;
      ccField.value = [...others, ...msg.cc.map((a) => a.address)].join(", ");
      showCcBcc.value = ccField.value.length > 0;
      subject.value = msg.subject.startsWith("Re:") ? msg.subject : `Re: ${msg.subject}`;
      bodyText.value = `${sigBlock}\n\nOn ${new Date(msg.date_unix * 1000).toLocaleString()}, ${msg.from_name || msg.from_addr} wrote:\n${quoted}`;
      inReplyTo.value = msg.message_id_header || null;
      references.value = msg.message_id_header || null;
    } else {
      toField.value = "";
      subject.value = msg.subject.startsWith("Fwd:") ? msg.subject : `Fwd: ${msg.subject}`;
      bodyText.value = `${sigBlock}\n\n---------- Forwarded message ---------\nFrom: ${msg.from_name || msg.from_addr} <${msg.from_addr}>\nSubject: ${msg.subject}\n\n${msg.body_text}`;
      inReplyTo.value = null;
      references.value = null;
    }
  },
);

watch([toField, ccField, bccField, subject, bodyText], () => {
  if (!props.open || !accountsStore.activeAccountId) return;
  if (autoSaveTimer) clearTimeout(autoSaveTimer);
  autoSaveTimer = setTimeout(async () => {
    const accountId = accountsStore.activeAccountId;
    if (!accountId) return;
    if (!toField.value.trim() && !subject.value.trim() && !bodyText.value.trim()) return;
    await saveDraft({
      id: draftId.value,
      account_id: accountId,
      to: parseAddressList(toField.value),
      cc: parseAddressList(ccField.value),
      bcc: parseAddressList(bccField.value),
      subject: subject.value,
      body_text: bodyText.value,
      body_html: null,
      in_reply_to: inReplyTo.value,
      references: references.value,
      updated_at_unix: Math.floor(Date.now() / 1000),
    });
    draftStatus.value = "Draft saved";
  }, 1500);
});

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
  const to = parseAddressList(toField.value);
  if (to.length === 0) {
    errorMsg.value = "At least one recipient is required.";
    return;
  }

  sending.value = true;
  try {
    await sendEmail(accountId, {
      to,
      cc: parseAddressList(ccField.value),
      bcc: parseAddressList(bccField.value),
      subject: subject.value.trim(),
      body_text: bodyText.value,
      body_html: null,
      in_reply_to: inReplyTo.value,
      references: references.value,
      attachments: attachments.value,
    });
    if (autoSaveTimer) clearTimeout(autoSaveTimer);
    if (draftId.value) await deleteDraft(draftId.value);
    emit("update:open", false);
    await mailStore.loadMessages();
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    sending.value = false;
  }
}
</script>

<template>
  <KModal
    :open="props.open"
    title="New Message"
    max-width="680px"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex flex-col gap-3">
      <div class="flex items-center justify-between text-[12px] text-[var(--k-text-muted)]">
        <span>From: {{ accountsStore.activeAccount?.email ?? "No account" }}</span>
        <button
          type="button"
          class="text-[var(--k-accent)] cursor-pointer hover:underline"
          @click="showCcBcc = !showCcBcc"
        >
          {{ showCcBcc ? "Hide Cc/Bcc" : "Cc / Bcc" }}
        </button>
      </div>

      <KInput v-model="toField" placeholder="To (comma-separated)" />
      <KInput v-if="showCcBcc" v-model="ccField" placeholder="Cc (comma-separated)" />
      <KInput v-if="showCcBcc" v-model="bccField" placeholder="Bcc (comma-separated)" />
      <KInput v-model="subject" placeholder="Subject" />

      <textarea
        v-model="bodyText"
        rows="10"
        placeholder="Write your message..."
        class="w-full p-3 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] focus:border-[var(--k-accent)] outline-none text-[13px] text-[var(--k-text-primary)] placeholder:text-[var(--k-text-dim)] resize-y"
      />

      <div v-if="attachments.length > 0" class="flex flex-wrap gap-1.5">
        <div
          v-for="(att, idx) in attachments"
          :key="`${att.filename}-${idx}`"
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[12px]"
        >
          <Paperclip class="w-3.5 h-3.5 text-[var(--k-text-dim)]" />
          <span>{{ att.filename }}</span>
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

    <template #footer>
      <div class="flex items-center justify-between w-full">
        <div class="flex items-center gap-2">
          <KButton variant="ghost" size="sm" @click="fileInput?.click()">
            <Paperclip class="w-3.5 h-3.5" />
            <span>Attach</span>
          </KButton>
          <span v-if="draftStatus" class="text-[11px] text-[var(--k-text-dim)]">
            {{ draftStatus }}
          </span>
        </div>
        <div class="flex items-center gap-2">
          <KButton variant="ghost" :disabled="sending" @click="onDiscard">
            <Trash2 class="w-3.5 h-3.5" />
            <span>Discard</span>
          </KButton>
          <KButton variant="primary" :disabled="sending" @click="onSend">
            <Loader2 v-if="sending" class="w-3.5 h-3.5 animate-spin" />
            <Send v-else class="w-3.5 h-3.5" />
            <span>Send</span>
          </KButton>
        </div>
      </div>
    </template>
  </KModal>
</template>
