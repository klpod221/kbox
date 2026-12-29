<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onMounted, ref } from "vue";
import { FileText, Filter, Plus, Sparkles, Trash2 } from "lucide-vue-next";
import {
  deleteRule,
  deleteTemplate,
  listRules,
  listTemplates,
  saveRule,
  saveTemplate,
} from "../../api/automation";
import type { EmailTemplate, MailRule } from "../../api/client";
import KBadge from "../ui/KBadge.vue";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KConfirmButton from "../ui/KConfirmButton.vue";
import KInput from "../ui/KInput.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";
import KSelect from "../ui/KSelect.vue";
import KSwitch from "../ui/KSwitch.vue";

const templates = ref<EmailTemplate[]>([]);
const rules = ref<MailRule[]>([]);

// Template form
const showTplForm = ref(false);
const tplName = ref("");
const tplSubject = ref("");
const tplBody = ref("");

// Rule form
const showRuleForm = ref(false);
const ruleName = ref("");
const ruleField = ref("from");
const ruleValue = ref("");
const ruleAction = ref("mark_read");

const fieldOptions = [
  { label: "From", value: "from" },
  { label: "Subject", value: "subject" },
  { label: "From or Subject", value: "any" },
];

const actionOptions = [
  { label: "Mark as read", value: "mark_read" },
  { label: "Add star", value: "star" },
  { label: "Move to Archive", value: "move_archive" },
  { label: "Move to Trash", value: "move_trash" },
];

async function reload() {
  const [tpls, rls] = await Promise.all([listTemplates(), listRules()]);
  templates.value = tpls;
  rules.value = rls;
}

onMounted(() => {
  void reload();
});

async function onSaveTpl() {
  if (!tplName.value.trim()) return;
  const html = tplBody.value
    .split("\n")
    .map((line) => `<p>${line.replace(/</g, "&lt;").replace(/>/g, "&gt;") || "<br>"}</p>`)
    .join("");
  await saveTemplate({
    name: tplName.value.trim(),
    subject: tplSubject.value.trim(),
    body_html: html,
    body_text: tplBody.value,
  });
  tplName.value = "";
  tplSubject.value = "";
  tplBody.value = "";
  showTplForm.value = false;
  await reload();
}

async function onDeleteTpl(id: string) {
  await deleteTemplate(id);
  await reload();
}

async function onSaveRule() {
  if (!ruleName.value.trim() || !ruleValue.value.trim()) return;
  await saveRule({
    name: ruleName.value.trim(),
    enabled: true,
    match_field: ruleField.value,
    match_value: ruleValue.value.trim(),
    action_kind: ruleAction.value,
  });
  ruleName.value = "";
  ruleValue.value = "";
  showRuleForm.value = false;
  await reload();
}

async function onToggleRule(rule: MailRule, enabled: boolean) {
  await saveRule({
    id: rule.id,
    name: rule.name,
    enabled,
    match_field: rule.match_field,
    match_value: rule.match_value,
    action_kind: rule.action_kind,
  });
  rule.enabled = enabled;
}

async function onDeleteRule(id: string) {
  await deleteRule(id);
  await reload();
}

function actionLabel(kind: string): string {
  return actionOptions.find((o) => o.value === kind)?.label ?? kind;
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <KSectionHeader
      title="Templates & Rules"
      description="Create reusable email templates and automatic filtering rules for incoming mail."
    >
      <template #icon>
        <Sparkles class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <!-- Templates -->
    <div class="flex flex-col gap-2.5">
      <div class="flex items-center justify-between">
        <span class="flex items-center gap-1.5 text-[13px] font-semibold text-[var(--k-text-primary)]">
          <FileText class="w-3.5 h-3.5 text-[var(--k-accent)]" />
          <span>Email Templates</span>
        </span>
        <KButton variant="secondary" size="sm" @click="showTplForm = !showTplForm">
          <Plus class="w-3.5 h-3.5" />
          <span>New Template</span>
        </KButton>
      </div>

      <KCard v-if="showTplForm" class="flex flex-col gap-2.5 border-[var(--k-accent-border)]">
        <KInput v-model="tplName" placeholder="Template name (e.g. Quick Reply)" />
        <KInput v-model="tplSubject" placeholder="Default subject (optional)" />
        <textarea
          v-model="tplBody"
          rows="4"
          placeholder="Template body..."
          class="w-full p-2.5 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] focus:border-[var(--k-accent)] outline-none text-[12px] text-[var(--k-text-primary)] resize-y"
        />
        <div class="flex justify-end gap-2">
          <KButton variant="ghost" size="sm" @click="showTplForm = false">Cancel</KButton>
          <KButton variant="primary" size="sm" @click="onSaveTpl">Save Template</KButton>
        </div>
      </KCard>

      <div
        v-if="templates.length === 0 && !showTplForm"
        class="p-4 rounded-[var(--k-radius-md)] border border-dashed border-[var(--k-border-strong)] text-[12px] text-[var(--k-text-dim)] text-center"
      >
        No templates saved yet.
      </div>

      <KCard
        v-for="tpl in templates"
        :key="tpl.id"
        class="flex items-center justify-between gap-3"
      >
        <div class="min-w-0 flex flex-col gap-0.5">
          <span class="text-[13px] font-medium text-[var(--k-text-primary)] truncate">
            {{ tpl.name }}
          </span>
          <span v-if="tpl.subject" class="text-[11px] text-[var(--k-text-muted)] truncate">
            Subject: {{ tpl.subject }}
          </span>
          <span class="text-[11px] text-[var(--k-text-dim)] line-clamp-1">
            {{ tpl.body_text }}
          </span>
        </div>
        <KConfirmButton @confirm="onDeleteTpl(tpl.id)">
          <template #icon>
            <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
          </template>
        </KConfirmButton>
      </KCard>
    </div>

    <!-- Auto Rules -->
    <div class="flex flex-col gap-2.5">
      <div class="flex items-center justify-between">
        <span class="flex items-center gap-1.5 text-[13px] font-semibold text-[var(--k-text-primary)]">
          <Filter class="w-3.5 h-3.5 text-[var(--k-accent)]" />
          <span>Auto Rules</span>
        </span>
        <KButton variant="secondary" size="sm" @click="showRuleForm = !showRuleForm">
          <Plus class="w-3.5 h-3.5" />
          <span>New Rule</span>
        </KButton>
      </div>

      <KCard v-if="showRuleForm" class="flex flex-col gap-2.5 border-[var(--k-accent-border)]">
        <KInput v-model="ruleName" placeholder="Rule name (e.g. Star invoices)" />
        <div class="grid grid-cols-2 gap-2">
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Match field</label>
            <KSelect v-model="ruleField" :options="fieldOptions" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Action</label>
            <KSelect v-model="ruleAction" :options="actionOptions" />
          </div>
        </div>
        <KInput v-model="ruleValue" placeholder="Contains text (e.g. invoice or @github.com)" />
        <div class="flex justify-end gap-2">
          <KButton variant="ghost" size="sm" @click="showRuleForm = false">Cancel</KButton>
          <KButton variant="primary" size="sm" @click="onSaveRule">Save Rule</KButton>
        </div>
      </KCard>

      <div
        v-if="rules.length === 0 && !showRuleForm"
        class="p-4 rounded-[var(--k-radius-md)] border border-dashed border-[var(--k-border-strong)] text-[12px] text-[var(--k-text-dim)] text-center"
      >
        No auto rules configured yet.
      </div>

      <KCard
        v-for="rule in rules"
        :key="rule.id"
        class="flex items-center justify-between gap-3"
      >
        <div class="min-w-0 flex flex-col gap-1">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="text-[13px] font-medium text-[var(--k-text-primary)] truncate">
              {{ rule.name }}
            </span>
            <KBadge variant="accent">{{ actionLabel(rule.action_kind) }}</KBadge>
          </div>
          <span class="text-[11px] text-[var(--k-text-dim)] truncate">
            When <strong>{{ rule.match_field }}</strong> contains "{{ rule.match_value }}"
          </span>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          <KSwitch
            :model-value="rule.enabled"
            @update:model-value="onToggleRule(rule, $event)"
          />
          <KConfirmButton @confirm="onDeleteRule(rule.id)">
            <template #icon>
              <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
            </template>
          </KConfirmButton>
        </div>
      </KCard>
    </div>
  </div>
</template>
