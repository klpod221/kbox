<script setup lang="ts">
import {
  Archive,
  Forward,
  Inbox,
  Reply,
  ReplyAll,
  Trash2,
} from "lucide-vue-next";
import { useMailStore } from "../../stores/mail";
import KButton from "../ui/KButton.vue";

const mailStore = useMailStore();

function formatFullDate(unix: number): string {
  return new Date(unix * 1000).toLocaleString();
}
</script>

<template>
  <main class="h-full flex flex-col bg-[var(--k-bg-secondary)]">
    <template v-if="mailStore.selectedMessage">
      <div
        class="px-4 py-2 border-b border-[var(--k-border-subtle)] flex items-center justify-between gap-2 bg-[var(--k-bg-tertiary)]"
      >
        <div class="flex items-center gap-1">
          <KButton variant="ghost" size="sm">
            <Reply class="w-3.5 h-3.5" />
            <span>Reply</span>
          </KButton>
          <KButton variant="ghost" size="sm">
            <ReplyAll class="w-3.5 h-3.5" />
            <span>Reply All</span>
          </KButton>
          <KButton variant="ghost" size="sm">
            <Forward class="w-3.5 h-3.5" />
            <span>Forward</span>
          </KButton>
        </div>
        <div class="flex items-center gap-1">
          <KButton variant="ghost" size="sm">
            <Archive class="w-3.5 h-3.5" />
            <span>Archive</span>
          </KButton>
          <KButton variant="ghost" size="sm">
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
      </header>

      <div class="flex-1 overflow-y-auto px-5 py-4">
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
      <p class="text-[12px] text-[var(--k-text-dim)] m-0 max-w-xs">
        Your encrypted vault and local FTS5 search index are ready.
      </p>
    </div>
  </main>
</template>
