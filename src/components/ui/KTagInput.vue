<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref } from "vue";
import { X } from "lucide-vue-next";

export interface KTagSuggestion {
  value: string;
  label?: string;
  description?: string;
}

export interface KTagInputProps {
  modelValue: string[];
  suggestions?: KTagSuggestion[];
  label?: string;
  placeholder?: string;
  validate?: (value: string) => boolean;
}

const props = withDefaults(defineProps<KTagInputProps>(), {
  suggestions: () => [],
  label: "",
  placeholder: "Add item...",
  validate: undefined,
});

const emit = defineEmits<{
  (e: "update:modelValue", value: string[]): void;
  (e: "search", query: string): void;
}>();

const draft = ref("");
const focused = ref(false);
const activeIndex = ref(0);
const inputRef = ref<HTMLInputElement | null>(null);
let searchTimer: ReturnType<typeof setTimeout> | null = null;

function isTagValid(val: string): boolean {
  return props.validate ? props.validate(val) : true;
}

const filteredSuggestions = computed(() => {
  const existing = new Set(props.modelValue.map((v) => v.toLowerCase()));
  return props.suggestions.filter((s) => !existing.has(s.value.toLowerCase()));
});

const showPopover = computed(
  () => focused.value && filteredSuggestions.value.length > 0,
);

function scheduleSearch(q: string) {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = setTimeout(() => {
    emit("search", q.trim());
    activeIndex.value = 0;
  }, 100);
}

function addTokens(raw: string) {
  const parts = raw
    .split(/[,;\s]+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
  if (parts.length === 0) return;

  const next = [...props.modelValue];
  const existing = new Set(next.map((v) => v.toLowerCase()));
  for (const part of parts) {
    if (!existing.has(part.toLowerCase())) {
      next.push(part);
      existing.add(part.toLowerCase());
    }
  }
  emit("update:modelValue", next);
  draft.value = "";
  scheduleSearch("");
}

function removeAt(idx: number) {
  const next = [...props.modelValue];
  next.splice(idx, 1);
  emit("update:modelValue", next);
}

function onInput(event: Event) {
  const val = (event.target as HTMLInputElement).value;
  if (val.includes(",") || val.includes(";")) {
    addTokens(val);
    return;
  }
  draft.value = val;
  scheduleSearch(val);
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === "ArrowDown" && showPopover.value) {
    event.preventDefault();
    activeIndex.value = (activeIndex.value + 1) % filteredSuggestions.value.length;
    return;
  }
  if (event.key === "ArrowUp" && showPopover.value) {
    event.preventDefault();
    activeIndex.value =
      (activeIndex.value - 1 + filteredSuggestions.value.length) %
      filteredSuggestions.value.length;
    return;
  }
  if (event.key === "Enter" || event.key === "Tab") {
    if (showPopover.value && event.key === "Enter" && !draft.value.includes("@")) {
      event.preventDefault();
      const chosen = filteredSuggestions.value[activeIndex.value];
      if (chosen) addTokens(chosen.value);
      return;
    }
    if (draft.value.trim().length > 0) {
      event.preventDefault();
      addTokens(draft.value);
      return;
    }
  }
  if (event.key === "Backspace" && draft.value.length === 0 && props.modelValue.length > 0) {
    removeAt(props.modelValue.length - 1);
  }
  if (event.key === "Escape") {
    focused.value = false;
  }
}

function onPaste(event: ClipboardEvent) {
  const text = event.clipboardData?.getData("text") ?? "";
  if (/[,;\s]/.test(text.trim())) {
    event.preventDefault();
    addTokens(text);
  }
}

function onFocus() {
  focused.value = true;
  scheduleSearch(draft.value);
}

function onBlur() {
  if (draft.value.trim().length > 0) {
    addTokens(draft.value);
  }
  setTimeout(() => {
    focused.value = false;
  }, 150);
}

function pickSuggestion(val: string) {
  addTokens(val);
  inputRef.value?.focus();
}
</script>

<template>
  <div class="relative">
    <div
      class="min-h-[var(--k-control-md)] px-2 py-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] hover:border-[var(--k-border-input-hover)] focus-within:border-[var(--k-accent)] flex items-center flex-wrap gap-1.5 cursor-text transition-colors"
      @click="inputRef?.focus()"
    >
      <span
        v-if="props.label"
        class="text-[11px] font-medium text-[var(--k-text-dim)] pr-1 shrink-0 select-none"
      >
        {{ props.label }}
      </span>

      <span
        v-for="(tag, idx) in props.modelValue"
        :key="`${tag}-${idx}`"
        class="inline-flex items-center gap-1 px-2 py-0.5 rounded-[var(--k-radius-sm)] text-[12px] leading-tight border"
        :class="
          isTagValid(tag)
            ? 'bg-[var(--k-bg-tertiary)] border-[var(--k-border-strong)] text-[var(--k-text-primary)]'
            : 'bg-[var(--k-bg-tertiary)] border-[var(--k-danger-solid)] text-[var(--k-danger-solid)]'
        "
      >
        <span class="truncate max-w-[220px]">{{ tag }}</span>
        <button
          type="button"
          class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
          @click.stop="removeAt(idx)"
        >
          <X class="w-3 h-3" />
        </button>
      </span>

      <input
        ref="inputRef"
        :value="draft"
        type="text"
        :placeholder="props.modelValue.length === 0 ? props.placeholder : ''"
        class="flex-1 min-w-[120px] bg-transparent border-0 outline-none text-[12px] text-[var(--k-text-primary)] placeholder:text-[var(--k-text-dim)] py-0.5"
        @input="onInput"
        @keydown="onKeydown"
        @paste="onPaste"
        @focus="onFocus"
        @blur="onBlur"
      />
    </div>

    <div
      v-if="showPopover"
      class="absolute left-0 right-0 top-full mt-1 z-[80] max-h-[200px] overflow-y-auto rounded-[var(--k-radius-md)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-strong)] p-1"
    >
      <button
        v-for="(item, idx) in filteredSuggestions"
        :key="item.value"
        type="button"
        class="w-full flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-[var(--k-radius-sm)] text-left text-[12px] cursor-pointer transition-colors"
        :class="
          idx === activeIndex
            ? 'bg-[var(--k-accent-bg)] text-[var(--k-text-primary)]'
            : 'text-[var(--k-text-secondary)] hover:bg-[var(--k-surface-hover)]'
        "
        @mousedown.prevent="pickSuggestion(item.value)"
      >
        <span class="font-medium truncate">
          {{ item.label || item.value }}
        </span>
        <span
          v-if="item.description"
          class="text-[11px] text-[var(--k-text-dim)] truncate shrink-0"
        >
          {{ item.description }}
        </span>
      </button>
    </div>
  </div>
</template>
