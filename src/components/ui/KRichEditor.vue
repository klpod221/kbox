<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from "vue";
import { EditorContent, useEditor } from "@tiptap/vue-3";
import StarterKit from "@tiptap/starter-kit";
import Image from "@tiptap/extension-image";
import Underline from "@tiptap/extension-underline";
import Link from "@tiptap/extension-link";
import TextAlign from "@tiptap/extension-text-align";
import Placeholder from "@tiptap/extension-placeholder";
import {
  AlignCenter,
  AlignLeft,
  AlignRight,
  Bold,
  Code,
  Heading1,
  Heading2,
  ImagePlus,
  Italic,
  Link2,
  List,
  ListOrdered,
  Quote,
  Redo2,
  RemoveFormatting,
  Strikethrough,
  Underline as UnderlineIcon,
  Undo2,
} from "lucide-vue-next";

export interface KRichEditorProps {
  modelValue: string;
  placeholder?: string;
  compact?: boolean;
  minHeight?: string;
}

const props = withDefaults(defineProps<KRichEditorProps>(), {
  placeholder: "Write your message...",
  compact: false,
  minHeight: "180px",
});

const emit = defineEmits<{
  (e: "update:modelValue", html: string): void;
  (e: "update:text", text: string): void;
  (e: "submit"): void;
}>();

const imageInputRef = ref<HTMLInputElement | null>(null);

const editor = useEditor({
  content: props.modelValue,
  extensions: [
    StarterKit.configure({
      link: false,
      underline: false,
    }),
    Underline,
    Image.configure({
      inline: false,
      allowBase64: true,
    }),
    Link.configure({
      openOnClick: false,
      autolink: true,
    }),
    TextAlign.configure({
      types: ["heading", "paragraph"],
    }),
    Placeholder.configure({
      placeholder: props.placeholder,
    }),
  ],
  editorProps: {
    attributes: {
      class:
        "k-rich-content outline-none px-3 py-2.5 text-[13px] leading-relaxed text-[var(--k-text-primary)]",
      style: `min-height: ${props.minHeight}`,
    },
    handleKeyDown(_view, event) {
      if ((event.ctrlKey || event.metaKey) && event.key === "Enter") {
        emit("submit");
        return true;
      }
      return false;
    },
  },
  onUpdate({ editor: ed }) {
    emit("update:modelValue", ed.getHTML());
    emit("update:text", ed.getText());
  },
});

watch(
  () => props.modelValue,
  (val) => {
    const ed = editor.value;
    if (!ed) return;
    if (ed.getHTML() !== val) {
      ed.commands.setContent(val, { emitUpdate: false });
    }
  },
);

onBeforeUnmount(() => {
  editor.value?.destroy();
});

function setLink() {
  const ed = editor.value;
  if (!ed) return;
  const previous = ed.getAttributes("link").href as string | undefined;
  const url = window.prompt("Enter URL", previous ?? "https://");
  if (url === null) return;
  if (url.trim() === "") {
    ed.chain().focus().extendMarkRange("link").unsetLink().run();
    return;
  }
  ed.chain().focus().extendMarkRange("link").setLink({ href: url.trim() }).run();
}

function onPickImage(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  if (file.size > 2 * 1024 * 1024) {
    input.value = "";
    return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    const src = typeof reader.result === "string" ? reader.result : "";
    if (src) {
      editor.value?.chain().focus().setImage({ src }).run();
    }
  };
  reader.readAsDataURL(file);
  input.value = "";
}

function btnClass(active: boolean): string {
  return active
    ? "w-7 h-7 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] bg-[var(--k-accent-bg)] text-[var(--k-accent)] border border-[var(--k-accent-border)] cursor-pointer transition-colors"
    : "w-7 h-7 inline-flex items-center justify-center rounded-[var(--k-radius-sm)] text-[var(--k-text-muted)] hover:bg-[var(--k-surface-hover)] hover:text-[var(--k-text-primary)] border border-transparent cursor-pointer transition-colors";
}
</script>

<template>
  <div
    class="flex flex-col flex-1 min-h-0 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] focus-within:border-[var(--k-accent)] overflow-hidden transition-colors"
  >
    <div
      v-if="editor"
      class="flex items-center flex-wrap gap-0.5 px-1.5 py-1 border-b border-[var(--k-border-subtle)] bg-[var(--k-bg-tertiary)] select-none"
    >
      <template v-if="!props.compact">
        <button
          type="button"
          title="Undo"
          :class="btnClass(false)"
          @click="editor.chain().focus().undo().run()"
        >
          <Undo2 class="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          title="Redo"
          :class="btnClass(false)"
          @click="editor.chain().focus().redo().run()"
        >
          <Redo2 class="w-3.5 h-3.5" />
        </button>
        <span class="w-px h-4 bg-[var(--k-border-subtle)] mx-1" />
        <button
          type="button"
          title="Heading 1"
          :class="btnClass(editor.isActive('heading', { level: 1 }))"
          @click="editor.chain().focus().toggleHeading({ level: 1 }).run()"
        >
          <Heading1 class="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          title="Heading 2"
          :class="btnClass(editor.isActive('heading', { level: 2 }))"
          @click="editor.chain().focus().toggleHeading({ level: 2 }).run()"
        >
          <Heading2 class="w-3.5 h-3.5" />
        </button>
        <span class="w-px h-4 bg-[var(--k-border-subtle)] mx-1" />
      </template>

      <button
        type="button"
        title="Bold"
        :class="btnClass(editor.isActive('bold'))"
        @click="editor.chain().focus().toggleBold().run()"
      >
        <Bold class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Italic"
        :class="btnClass(editor.isActive('italic'))"
        @click="editor.chain().focus().toggleItalic().run()"
      >
        <Italic class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Underline"
        :class="btnClass(editor.isActive('underline'))"
        @click="editor.chain().focus().toggleUnderline().run()"
      >
        <UnderlineIcon class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Strikethrough"
        :class="btnClass(editor.isActive('strike'))"
        @click="editor.chain().focus().toggleStrike().run()"
      >
        <Strikethrough class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Code"
        :class="btnClass(editor.isActive('code'))"
        @click="editor.chain().focus().toggleCode().run()"
      >
        <Code class="w-3.5 h-3.5" />
      </button>

      <span class="w-px h-4 bg-[var(--k-border-subtle)] mx-1" />

      <button
        type="button"
        title="Bullet list"
        :class="btnClass(editor.isActive('bulletList'))"
        @click="editor.chain().focus().toggleBulletList().run()"
      >
        <List class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Numbered list"
        :class="btnClass(editor.isActive('orderedList'))"
        @click="editor.chain().focus().toggleOrderedList().run()"
      >
        <ListOrdered class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Quote"
        :class="btnClass(editor.isActive('blockquote'))"
        @click="editor.chain().focus().toggleBlockquote().run()"
      >
        <Quote class="w-3.5 h-3.5" />
      </button>

      <template v-if="!props.compact">
        <span class="w-px h-4 bg-[var(--k-border-subtle)] mx-1" />
        <button
          type="button"
          title="Align left"
          :class="btnClass(editor.isActive({ textAlign: 'left' }))"
          @click="editor.chain().focus().setTextAlign('left').run()"
        >
          <AlignLeft class="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          title="Align center"
          :class="btnClass(editor.isActive({ textAlign: 'center' }))"
          @click="editor.chain().focus().setTextAlign('center').run()"
        >
          <AlignCenter class="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          title="Align right"
          :class="btnClass(editor.isActive({ textAlign: 'right' }))"
          @click="editor.chain().focus().setTextAlign('right').run()"
        >
          <AlignRight class="w-3.5 h-3.5" />
        </button>
      </template>

      <span class="w-px h-4 bg-[var(--k-border-subtle)] mx-1" />

      <button
        type="button"
        title="Insert link"
        :class="btnClass(editor.isActive('link'))"
        @click="setLink"
      >
        <Link2 class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Insert image"
        :class="btnClass(false)"
        @click="imageInputRef?.click()"
      >
        <ImagePlus class="w-3.5 h-3.5" />
      </button>
      <button
        type="button"
        title="Clear formatting"
        :class="btnClass(false)"
        @click="editor.chain().focus().clearNodes().unsetAllMarks().run()"
      >
        <RemoveFormatting class="w-3.5 h-3.5" />
      </button>
      <input
        ref="imageInputRef"
        type="file"
        accept="image/*"
        class="hidden"
        @change="onPickImage"
      />
    </div>

    <EditorContent :editor="editor" class="flex-1 min-h-0 overflow-y-auto" />
  </div>
</template>

<style scoped>
:deep(.k-rich-content p) {
  margin: 0 0 0.45em;
}
:deep(.k-rich-content h1) {
  font-size: 1.35em;
  font-weight: 700;
  margin: 0.4em 0;
}
:deep(.k-rich-content h2) {
  font-size: 1.15em;
  font-weight: 600;
  margin: 0.4em 0;
}
:deep(.k-rich-content ul),
:deep(.k-rich-content ol) {
  padding-left: 1.4em;
  margin: 0.35em 0;
}
:deep(.k-rich-content ul) {
  list-style: disc;
}
:deep(.k-rich-content ol) {
  list-style: decimal;
}
:deep(.k-rich-content blockquote) {
  border-left: 3px solid var(--k-border-strong);
  padding-left: 0.8em;
  margin: 0.45em 0;
  color: var(--k-text-muted);
}
:deep(.k-rich-content code) {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 0.92em;
  background: var(--k-bg-tertiary);
  padding: 0.1em 0.35em;
  border-radius: 4px;
}
:deep(.k-rich-content a) {
  color: var(--k-accent);
  text-decoration: underline;
}
:deep(.k-rich-content p.is-editor-empty:first-child::before) {
  color: var(--k-text-dim);
  content: attr(data-placeholder);
  float: left;
  height: 0;
  pointer-events: none;
}
</style>
