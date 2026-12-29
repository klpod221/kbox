<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { ref, watch } from "vue";
import {
  Archive,
  Forward,
  ImageOff,
  Inbox,
  Paperclip,
  Reply,
  ReplyAll,
  Trash2,
} from "lucide-vue-next";
import { sanitizeHtml } from "../../api/mail";
import type { SanitizedHtml } from "../../api/client";
import { useMailStore } from "../../stores/mail";
import { useUiStore } from "../../stores/ui";
import KButton from "../ui/KButton.vue";

const mailStore = useMailStore();
const uiStore = useUiStore();

const allowRemoteImages = ref(uiStore.remoteImagesPolicy === "allow");
const sanitized = ref<SanitizedHtml | null>(null);

watch(
  [() => mailStore.selectedMessage?.id, () => uiStore.remoteImagesPolicy],
  () => {
    allowRemoteImages.value = uiStore.remoteImagesPolicy === "allow";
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
  <main class="h-full flex flex-col bg-[var(--k-bg-secondary)]">
    <template v-if="mailStore.selectedMessage">
      <div
        class="px-4 py-2 border-b border-[var(--k-border-subtle)] flex items-center justify-between gap-2 bg-[var(--k-bg-tertiary)]"
      >
        <div class="flex items-center gap-1">
          <KButton
            variant="ghost"
            size="sm"
            @click="uiStore.openCompose({ kind: 'reply', message: mailStore.selectedMessage })"
          >
            <Reply class="w-3.5 h-3.5" />
            <span>Reply</span>
          </KButton>
          <KButton
            variant="ghost"
            size="sm"
            @click="uiStore.openCompose({ kind: 'reply_all', message: mailStore.selectedMessage })"
          >
            <ReplyAll class="w-3.5 h-3.5" />
            <span>Reply All</span>
          </KButton>
          <KButton
            variant="ghost"
            size="sm"
            @click="uiStore.openCompose({ kind: 'forward', message: mailStore.selectedMessage })"
          >
            <Forward class="w-3.5 h-3.5" />
            <span>Forward</span>
          </KButton>
        </div>
        <div class="flex items-center gap-1">
          <KButton
            variant="ghost"
            size="sm"
            @click="mailStore.archiveMessagesAction([mailStore.selectedMessage.id])"
          >
            <Archive class="w-3.5 h-3.5" />
            <span>Archive</span>
          </KButton>
          <KButton
            variant="ghost"
            size="sm"
            @click="mailStore.deleteMessagesAction([mailStore.selectedMessage.id])"
          >
            <Trash2 class="w-3.5 h-3.5" />
            <span>Delete</span>
          </KButton>
        </div>
      </div>

      <header class="px-5 py-4 border-b border-[var(--k-border-subtle)] flex flex-col gap-2">
        <h1 class="text-[18px] font-semibold m-0 text-[var(--k-text-primary)]">
          {{ mailStore.selectedMessage.subject || "(No subject)" }}
        </h1>
        <div class="flex items-center justify-between gap-4 text-[12px]">
          <div class="min-w-0">
            <span class="font-medium text-[var(--k-text-primary)]">
              {{ mailStore.selectedMessage.from_name || mailStore.selectedMessage.from_addr }}
            </span>
            <span class="text-[var(--k-text-muted)] ml-1.5">
              &lt;{{ mailStore.selectedMessage.from_addr }}&gt;
            </span>
          </div>
          <span class="text-[var(--k-text-dim)] shrink-0">
            {{ formatFullDate(mailStore.selectedMessage.date_unix) }}
          </span>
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
        class="px-5 py-2 border-b border-[var(--k-border-subtle)] bg-[var(--k-bg-tertiary)] flex items-center justify-between gap-3 text-[12px]"
      >
        <span class="flex items-center gap-2 text-[var(--k-text-secondary)]">
          <ImageOff class="w-4 h-4 text-[var(--k-accent)] shrink-0" />
          Remote images are hidden.
        </span>
        <KButton variant="secondary" size="sm" @click="allowRemoteImages = true">
          Load images
        </KButton>
      </div>

      <iframe
        v-if="sanitized"
        sandbox="allow-popups allow-popups-to-escape-sandbox"
        :srcdoc="sanitized.html"
        class="w-full flex-1 min-h-0 border-0 bg-white"
        title="Message content"
      />
      <div v-else class="flex-1 overflow-y-auto px-5 py-4">
        <pre
          class="whitespace-pre-wrap font-sans text-[13px] leading-relaxed m-0 text-[var(--k-text-primary)]"
        >{{ mailStore.selectedMessage.body_text }}</pre>
      </div>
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
