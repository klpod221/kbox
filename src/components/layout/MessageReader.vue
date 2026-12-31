<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  Archive,
  ArrowLeft,
  Calendar,
  Clock,
  Download,
  Forward,
  ImageOff,
  Inbox,
  Loader2,
  MapPin,
  Moon,
  Paperclip,
  Printer,
  Reply,
  ReplyAll,
  Sun,
  Trash2,
  TriangleAlert,
  User,
} from "lucide-vue-next";
import { snoozeMessage } from "../../api/automation";
import { downloadAttachment, sanitizeHtml } from "../../api/mail";
import { openExternalUrl } from "../../api/settings";
import type { AttachmentMeta, AttachmentRisk, SanitizedHtml } from "../../api/client";
import { useViewport } from "../../composables/useViewport";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import InlineReplyBox from "./InlineReplyBox.vue";
import KButton from "../ui/KButton.vue";
import KModal from "../ui/KModal.vue";
import KTooltip from "../ui/KTooltip.vue";

const mailStore = useMailStore();
const uiStore = useUiStore();
const { mode } = useViewport();

const allowRemoteImages = ref(uiStore.remoteImagesPolicy === "allow");
const sanitized = ref<SanitizedHtml | null>(null);
const inlineMode = ref<"reply" | "reply_all" | "forward" | null>(null);
const darkReader = ref(false);
const downloadingId = ref<string | null>(null);
const iframeRef = ref<HTMLIFrameElement | null>(null);
const showSnoozeMenu = ref(false);
const pendingRisk = ref<{ att: AttachmentMeta; risk: AttachmentRisk } | null>(null);

const RISKY_EXT_RE = /\.(exe|msi|bat|cmd|com|scr|pif|vbs|vbe|js|jse|wsf|wsh|ps1|psm1|sh|bash|appimage|run|deb|rpm|dmg|pkg|apk|jar|hta|lnk|reg|dll|so|dylib|iso|img)$/i;
const WARNING_EXT_RE = /\.(docm|xlsm|pptm|dotm|xltm|html|htm|svg)$/i;

function attachmentRiskHint(filename: string): "danger" | "warning" | "safe" {
  if (/[\u202E\u202D\u2066-\u2069]/.test(filename) || RISKY_EXT_RE.test(filename)) {
    return "danger";
  }
  if (WARNING_EXT_RE.test(filename)) {
    return "warning";
  }
  return "safe";
}

const earlierThreadMessages = computed(() => {
  const curId = mailStore.selectedMessage?.id;
  if (!uiStore.conversationView || mailStore.threadMessages.length <= 1) return [];
  return mailStore.threadMessages.filter((m) => m.id !== curId);
});

async function onSnooze(hours: number, label: string) {
  const msg = mailStore.selectedMessage;
  if (!msg) return;
  showSnoozeMenu.value = false;
  await snoozeMessage(msg.id, Math.floor(Date.now() / 1000) + hours * 3600);
  uiStore.showToast(`Snoozed ${label}`, { variant: "success" });
}

async function onDownloadAttachment(att: AttachmentMeta, allowDangerous = false) {
  const msg = mailStore.selectedMessage;
  if (!msg || downloadingId.value) return;
  downloadingId.value = att.id;
  try {
    const res = await downloadAttachment(msg.id, att.id, allowDangerous);
    if (res.status === "danger_blocked") {
      pendingRisk.value = { att, risk: res.risk };
      return;
    }
    if (res.status === "saved") {
      uiStore.showToast(`Saved ${att.filename}`, { kind: "success" });
    }
  } catch (err) {
    uiStore.showToast(err instanceof Error ? err.message : String(err), {
      kind: "error",
    });
  } finally {
    downloadingId.value = null;
  }
}

async function onConfirmDangerousDownload() {
  const target = pendingRisk.value;
  pendingRisk.value = null;
  if (!target) return;
  await onDownloadAttachment(target.att, true);
}

function onPrint() {
  try {
    iframeRef.value?.contentWindow?.print();
  } catch {
    window.print();
  }
}

const wiredIframeDocs = new WeakSet<Document>();

function handleIframeLinkClick(event: MouseEvent) {
  if (event.type === "auxclick" && event.button !== 1) return;
  const target = event.target as Element | null;
  const anchor = target?.closest?.("a[href], area[href]");
  if (!anchor) return;
  const href = (anchor.getAttribute("href") ?? "").trim();
  if (!href || href.startsWith("#")) return;
  event.preventDefault();
  event.stopPropagation();
  if (/^(https?:|mailto:)/i.test(href)) {
    void openExternalUrl(href).catch((err) => {
      uiStore.showToast(err instanceof Error ? err.message : String(err), {
        kind: "error",
      });
    });
  }
}

function onIframeLoad() {
  const doc = iframeRef.value?.contentDocument;
  if (!doc || wiredIframeDocs.has(doc)) return;
  wiredIframeDocs.add(doc);
  doc.addEventListener("click", handleIframeLinkClick, true);
  doc.addEventListener("auxclick", handleIframeLinkClick, true);
}

watch(
  [() => mailStore.selectedMessage?.id, () => uiStore.remoteImagesPolicy],
  () => {
    allowRemoteImages.value = uiStore.remoteImagesPolicy === "allow";
    inlineMode.value = null;
  },
);

watch(
  [() => mailStore.selectedMessage, allowRemoteImages],
  async ([msg, allow]) => {
    if (!msg?.body_html) {
      sanitized.value = null;
      return;
    }
    sanitized.value = await sanitizeHtml(msg.body_html, allow);
  },
  { immediate: true },
);

const senderInitials = computed(() => {
  const m = mailStore.selectedMessage;
  if (!m) return "?";
  const src = (m.from_name || m.from_addr || "?").trim();
  const parts = src.split(/\s+/).filter(Boolean);
  if (parts.length >= 2) return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
  return src.slice(0, 2).toUpperCase();
});

const recipientsSummary = computed(() => {
  const m = mailStore.selectedMessage;
  if (!m) return "";
  return m.to.map((a) => a.name || a.address).join(", ");
});

function formatFullDate(unix: number): string {
  return new Date(unix * 1000).toLocaleString();
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}
</script>

<template>
  <main class="h-full flex flex-col bg-[var(--k-bg-secondary)] min-w-0">
    <template v-if="mailStore.selectedMessage">
      <div
        class="px-3 py-2 border-b border-[var(--k-border-subtle)] flex items-center justify-between gap-2 bg-[var(--k-bg-tertiary)] shrink-0"
      >
        <div class="flex items-center gap-1 min-w-0">
          <KButton
            v-if="mode === 'compact'"
            variant="ghost"
            size="sm"
            @click="mailStore.resetSelection()"
          >
            <ArrowLeft class="w-4 h-4" />
          </KButton>
          <KTooltip text="Reply">
            <KButton variant="ghost" size="sm" @click="inlineMode = 'reply'">
              <Reply class="w-3.5 h-3.5" />
              <span class="hidden xl:inline">Reply</span>
            </KButton>
          </KTooltip>
          <KTooltip text="Reply All">
            <KButton variant="ghost" size="sm" @click="inlineMode = 'reply_all'">
              <ReplyAll class="w-3.5 h-3.5" />
              <span class="hidden xl:inline">Reply All</span>
            </KButton>
          </KTooltip>
          <KTooltip text="Forward">
            <KButton variant="ghost" size="sm" @click="inlineMode = 'forward'">
              <Forward class="w-3.5 h-3.5" />
              <span class="hidden xl:inline">Forward</span>
            </KButton>
          </KTooltip>
        </div>

        <div class="flex items-center gap-1 shrink-0 relative">
          <KTooltip text="Snooze">
            <KButton variant="ghost" size="sm" @click="showSnoozeMenu = !showSnoozeMenu">
              <Clock class="w-3.5 h-3.5" />
            </KButton>
          </KTooltip>
          <div
            v-if="showSnoozeMenu"
            class="absolute right-0 top-full mt-1 z-30 w-[160px] p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] flex flex-col"
          >
            <button
              type="button"
              class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
              @click="onSnooze(3, 'for 3 hours')"
            >
              In 3 hours
            </button>
            <button
              type="button"
              class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
              @click="onSnooze(24, 'until tomorrow')"
            >
              Tomorrow
            </button>
            <button
              type="button"
              class="text-left px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-[12px] hover:bg-[var(--k-accent-bg)] cursor-pointer"
              @click="onSnooze(24 * 7, 'until next week')"
            >
              Next week
            </button>
          </div>
          <KTooltip :text="darkReader ? 'Light email background' : 'Dark email background'">
            <KButton variant="ghost" size="sm" @click="darkReader = !darkReader">
              <Sun v-if="darkReader" class="w-3.5 h-3.5" />
              <Moon v-else class="w-3.5 h-3.5" />
            </KButton>
          </KTooltip>
          <KTooltip text="Print">
            <KButton variant="ghost" size="sm" @click="onPrint">
              <Printer class="w-3.5 h-3.5" />
            </KButton>
          </KTooltip>
          <KTooltip text="Archive">
            <KButton
              variant="ghost"
              size="sm"
              @click="mailStore.archiveMessagesAction([mailStore.selectedMessage.id])"
            >
              <Archive class="w-3.5 h-3.5" />
              <span class="hidden xl:inline">Archive</span>
            </KButton>
          </KTooltip>
          <KTooltip text="Delete">
            <KButton
              variant="ghost"
              size="sm"
              @click="mailStore.deleteMessagesAction([mailStore.selectedMessage.id])"
            >
              <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
              <span class="hidden xl:inline">Delete</span>
            </KButton>
          </KTooltip>
        </div>
      </div>

      <header class="px-5 py-3.5 border-b border-[var(--k-border-subtle)] flex flex-col gap-2 shrink-0">
        <h1 class="text-[17px] font-semibold m-0 text-[var(--k-text-primary)] leading-snug break-words">
          {{ mailStore.selectedMessage.subject || "(No subject)" }}
        </h1>
        <div class="flex items-start gap-3">
          <div
            class="w-8 h-8 rounded-full bg-[var(--k-accent-bg)] border border-[var(--k-accent-border)] text-[var(--k-accent)] text-[11px] font-semibold flex items-center justify-center shrink-0"
          >
            {{ senderInitials }}
          </div>
          <div class="flex-1 min-w-0 flex flex-col gap-0.5">
            <div class="flex items-baseline justify-between gap-3 flex-wrap">
              <div class="min-w-0 text-[12px]">
                <span class="font-semibold text-[var(--k-text-primary)]">
                  {{ mailStore.selectedMessage.from_name || mailStore.selectedMessage.from_addr }}
                </span>
                <span class="text-[var(--k-text-muted)] ml-1.5">
                  &lt;{{ mailStore.selectedMessage.from_addr }}&gt;
                </span>
              </div>
              <span class="text-[11px] text-[var(--k-text-dim)] shrink-0">
                {{ formatFullDate(mailStore.selectedMessage.date_unix) }}
              </span>
            </div>
            <div
              v-if="recipientsSummary"
              class="text-[11px] text-[var(--k-text-dim)] truncate"
            >
              To: {{ recipientsSummary }}
            </div>
          </div>
        </div>

        <div
          v-if="mailStore.selectedMessage.attachments.length > 0"
          class="flex flex-wrap gap-1.5 pt-1"
        >
          <button
            v-for="att in mailStore.selectedMessage.attachments"
            :key="att.id"
            type="button"
            class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border text-[12px] text-[var(--k-text-secondary)] hover:text-[var(--k-text-primary)] cursor-pointer transition-colors disabled:opacity-60"
            :class="
              attachmentRiskHint(att.filename) === 'danger'
                ? 'border-[var(--k-danger-solid)]/60 hover:border-[var(--k-danger-solid)]'
                : attachmentRiskHint(att.filename) === 'warning'
                  ? 'border-[#f59e0b80] hover:border-[#f59e0b]'
                  : 'border-[var(--k-border-subtle)] hover:border-[var(--k-accent)]'
            "
            :disabled="downloadingId === att.id"
            :title="`Save ${att.filename}`"
            @click="onDownloadAttachment(att)"
          >
            <Loader2 v-if="downloadingId === att.id" class="w-3.5 h-3.5 animate-spin text-[var(--k-accent)]" />
            <TriangleAlert
              v-else-if="attachmentRiskHint(att.filename) === 'danger'"
              class="w-3.5 h-3.5 text-[var(--k-danger-solid)]"
            />
            <TriangleAlert
              v-else-if="attachmentRiskHint(att.filename) === 'warning'"
              class="w-3.5 h-3.5 text-[#f59e0b]"
            />
            <Paperclip v-else class="w-3.5 h-3.5 text-[var(--k-text-dim)]" />
            <span>{{ att.filename }}</span>
            <span class="text-[11px] text-[var(--k-text-dim)]">
              ({{ formatBytes(att.size_bytes) }})
            </span>
            <Download class="w-3 h-3 text-[var(--k-text-dim)]" />
          </button>
        </div>
      </header>

      <div
        v-if="mailStore.selectedMessage.calendar"
        class="mx-5 mt-3 p-3 rounded-[var(--k-radius-md)] bg-[var(--k-accent-bg)] border border-[var(--k-accent-border)] flex flex-col gap-1.5 shrink-0"
      >
        <div class="flex items-center gap-2 text-[13px] font-semibold text-[var(--k-text-primary)]">
          <Calendar class="w-4 h-4 text-[var(--k-accent)] shrink-0" />
          <span class="truncate">{{ mailStore.selectedMessage.calendar.summary }}</span>
        </div>
        <div class="flex flex-wrap gap-x-4 gap-y-1 text-[11px] text-[var(--k-text-secondary)]">
          <span v-if="mailStore.selectedMessage.calendar.start">
            {{ mailStore.selectedMessage.calendar.start }}
            <template v-if="mailStore.selectedMessage.calendar.end">
              → {{ mailStore.selectedMessage.calendar.end }}
            </template>
          </span>
          <span v-if="mailStore.selectedMessage.calendar.location" class="inline-flex items-center gap-1">
            <MapPin class="w-3 h-3 text-[var(--k-text-dim)]" />
            {{ mailStore.selectedMessage.calendar.location }}
          </span>
          <span v-if="mailStore.selectedMessage.calendar.organizer" class="inline-flex items-center gap-1">
            <User class="w-3 h-3 text-[var(--k-text-dim)]" />
            {{ mailStore.selectedMessage.calendar.organizer }}
          </span>
        </div>
      </div>

      <div
        v-if="earlierThreadMessages.length > 0"
        class="px-5 py-2 border-b border-[var(--k-border-subtle)] bg-[var(--k-bg-primary)] flex flex-col gap-1.5 shrink-0 max-h-[140px] overflow-y-auto"
      >
        <button
          v-for="prev in earlierThreadMessages"
          :key="prev.id"
          type="button"
          class="flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-subtle)] hover:border-[var(--k-accent)] text-left cursor-pointer text-[12px]"
          @click="mailStore.selectMessage(prev.id)"
        >
          <span class="font-medium text-[var(--k-text-primary)] truncate">
            {{ prev.from_name || prev.from_addr }}
          </span>
          <span class="text-[var(--k-text-muted)] truncate flex-1">{{ prev.snippet }}</span>
          <span class="text-[11px] text-[var(--k-text-dim)] shrink-0">
            {{ formatFullDate(prev.date_unix) }}
          </span>
        </button>
      </div>

      <div
        v-if="sanitized?.has_remote_images && !allowRemoteImages"
        class="px-5 py-2 border-b border-[var(--k-border-subtle)] bg-[var(--k-bg-tertiary)] flex items-center justify-between gap-3 text-[12px] shrink-0"
      >
        <span class="flex items-center gap-2 text-[var(--k-text-secondary)]">
          <ImageOff class="w-4 h-4 text-[var(--k-accent)] shrink-0" />
          Remote images are hidden.
        </span>
        <KButton variant="secondary" size="sm" @click="allowRemoteImages = true">
          Load images
        </KButton>
      </div>

      <div
        v-if="mailStore.hydratingBody && !mailStore.selectedMessage.body_loaded"
        class="flex-1 flex flex-col items-center justify-center gap-2 text-[var(--k-text-muted)] min-h-0"
      >
        <Loader2 class="w-5 h-5 animate-spin text-[var(--k-accent)]" />
        <span class="text-[12px]">Loading message content...</span>
      </div>
      <iframe
        v-else-if="sanitized"
        ref="iframeRef"
        sandbox="allow-same-origin"
        :srcdoc="sanitized.html"
        class="w-full flex-1 min-h-0 border-0 bg-white transition-[filter]"
        :style="darkReader ? 'filter: invert(0.92) hue-rotate(180deg);' : undefined"
        title="Message content"
        @load="onIframeLoad"
      />
      <div v-else class="flex-1 overflow-y-auto px-5 py-4 min-h-0">
        <pre
          class="whitespace-pre-wrap font-sans text-[13px] leading-relaxed m-0 text-[var(--k-text-primary)]"
        >{{ mailStore.selectedMessage.body_text }}</pre>
      </div>

      <InlineReplyBox
        v-if="inlineMode"
        :mode="inlineMode"
        :message="mailStore.selectedMessage"
        @close="inlineMode = null"
      />
    </template>

    <div
      v-else
      class="flex-1 flex flex-col items-center justify-center gap-2 text-[var(--k-text-dim)] p-8 text-center"
    >
      <Inbox class="w-10 h-10 opacity-40" />
      <p class="text-[14px] font-medium text-[var(--k-text-secondary)] m-0">
        Select a message to read
      </p>
    </div>

    <KModal
      :open="pendingRisk !== null"
      :title="pendingRisk?.risk.level === 'danger' ? 'Security Warning: Dangerous File' : 'Caution: Potentially Unsafe File'"
      max-width="460px"
      @update:open="(v) => { if (!v) pendingRisk = null; }"
    >
      <div v-if="pendingRisk" class="flex flex-col gap-3 text-[13px]">
        <div class="flex items-start gap-2.5">
          <TriangleAlert
            class="w-5 h-5 shrink-0 mt-0.5"
            :class="pendingRisk.risk.level === 'danger' ? 'text-[var(--k-danger-solid)]' : 'text-[#f59e0b]'"
          />
          <div class="min-w-0">
            <div class="font-semibold text-[var(--k-text-primary)] break-all">
              {{ pendingRisk.att.filename }}
            </div>
            <p class="text-[12px] text-[var(--k-text-muted)] m-0 mt-1">
              KBox detected potential risks in this attachment:
            </p>
          </div>
        </div>
        <ul class="m-0 pl-5 flex flex-col gap-1 text-[12px] text-[var(--k-text-secondary)]">
          <li v-for="(reason, idx) in pendingRisk.risk.reasons" :key="idx">
            {{ reason }}
          </li>
        </ul>
        <p class="text-[12px] text-[var(--k-text-muted)] m-0">
          Only save this file if you trust the sender.
        </p>
      </div>
      <template #footer>
        <KButton variant="primary" size="sm" @click="pendingRisk = null">
          Cancel
        </KButton>
        <KButton variant="danger" size="sm" @click="onConfirmDangerousDownload">
          Save anyway
        </KButton>
      </template>
    </KModal>
  </main>
</template>
