<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  Archive,
  ArrowLeft,
  Forward,
  ImageOff,
  Inbox,
  Loader2,
  Paperclip,
  Reply,
  ReplyAll,
  Trash2,
} from "lucide-vue-next";
import { sanitizeHtml } from "../../api/mail";
import type { SanitizedHtml } from "../../api/client";
import { useViewport } from "../../composables/useViewport";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import InlineReplyBox from "./InlineReplyBox.vue";
import KButton from "../ui/KButton.vue";
import KTooltip from "../ui/KTooltip.vue";

const mailStore = useMailStore();
const uiStore = useUiStore();
const { mode } = useViewport();

const allowRemoteImages = ref(uiStore.remoteImagesPolicy === "allow");
const sanitized = ref<SanitizedHtml | null>(null);
const inlineMode = ref<"reply" | "reply_all" | "forward" | null>(null);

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

        <div class="flex items-center gap-1 shrink-0">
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
          <div
            v-for="att in mailStore.selectedMessage.attachments"
            :key="att.id"
            class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] text-[12px] text-[var(--k-text-secondary)]"
          >
            <Paperclip class="w-3.5 h-3.5 text-[var(--k-text-dim)]" />
            <span>{{ att.filename }}</span>
            <span class="text-[11px] text-[var(--k-text-dim)]">
              ({{ formatBytes(att.size_bytes) }})
            </span>
          </div>
        </div>
      </header>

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
        sandbox="allow-popups allow-popups-to-escape-sandbox"
        :srcdoc="sanitized.html"
        class="w-full flex-1 min-h-0 border-0 bg-white"
        title="Message content"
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
  </main>
</template>
