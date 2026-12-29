<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onMounted, reactive, ref } from "vue";
import { CheckCircle2, Loader2, Plus, Trash2, Users } from "lucide-vue-next";
import { useAccountsStore } from "../../stores/accounts";
import { useCredentialsStore } from "../../stores/credentials";
import { useUiStore } from "../../stores/ui";
import type { Account } from "../../api/client";
import KBadge from "../ui/KBadge.vue";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KConfirmButton from "../ui/KConfirmButton.vue";
import KInput from "../ui/KInput.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";

const accountsStore = useAccountsStore();
const credentialsStore = useCredentialsStore();
const uiStore = useUiStore();

const nameDrafts = reactive<Record<string, string>>({});
const signatureDrafts = reactive<Record<string, string>>({});
const passwordDrafts = reactive<Record<string, string>>({});
const savedNameId = ref<string | null>(null);
const savedSigId = ref<string | null>(null);
const savedPwId = ref<string | null>(null);
const pwBusyId = ref<string | null>(null);
const pwError = reactive<Record<string, string>>({});

onMounted(async () => {
  await credentialsStore.loadAll();
  for (const acc of accountsStore.accounts) {
    nameDrafts[acc.id] = acc.display_name;
    signatureDrafts[acc.id] = acc.signature;
    passwordDrafts[acc.id] = "";
    pwError[acc.id] = "";
  }
});

function credentialLabel(acc: Account): string {
  if (acc.oauth_app_id) {
    const app = credentialsStore.oauthApps.find((a) => a.id === acc.oauth_app_id);
    if (app) return `OAuth: ${app.name}`;
  }
  if (acc.password_id) {
    const pw = credentialsStore.savedPasswords.find((p) => p.id === acc.password_id);
    if (pw) return `Password: ${pw.name}`;
  }
  return acc.auth_kind === "imap_password" ? "App Password" : "OAuth2";
}

async function onSaveDisplayName(accountId: string) {
  await accountsStore.saveDisplayName(accountId, nameDrafts[accountId] ?? "");
  savedNameId.value = accountId;
  setTimeout(() => {
    if (savedNameId.value === accountId) savedNameId.value = null;
  }, 1500);
}

async function onSaveSignature(accountId: string) {
  await accountsStore.saveSignature(accountId, signatureDrafts[accountId] ?? "");
  savedSigId.value = accountId;
  setTimeout(() => {
    if (savedSigId.value === accountId) savedSigId.value = null;
  }, 1500);
}

async function onUpdatePassword(accountId: string) {
  const pw = passwordDrafts[accountId] ?? "";
  pwError[accountId] = "";
  if (!pw) {
    pwError[accountId] = "Enter a new password.";
    return;
  }
  pwBusyId.value = accountId;
  try {
    await accountsStore.updatePassword(accountId, pw);
    passwordDrafts[accountId] = "";
    savedPwId.value = accountId;
    setTimeout(() => {
      if (savedPwId.value === accountId) savedPwId.value = null;
    }, 1500);
  } catch (err) {
    pwError[accountId] = err instanceof Error ? err.message : String(err);
  } finally {
    pwBusyId.value = null;
  }
}

async function onRemoveAccount(accountId: string) {
  await accountsStore.deleteAccount(accountId);
  await credentialsStore.loadAll();
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <KSectionHeader
      title="Accounts"
      description="Manage connected email accounts, signatures, and linked credentials."
    >
      <template #icon>
        <Users class="w-4 h-4" />
      </template>
      <template #action>
        <KButton variant="primary" size="sm" @click="uiStore.activeModal = 'add_account'">
          <Plus class="w-3.5 h-3.5" />
          <span>Add Account</span>
        </KButton>
      </template>
    </KSectionHeader>

    <div v-if="accountsStore.accounts.length === 0" class="py-8 text-center">
      <p class="text-[13px] text-[var(--k-text-dim)] m-0">No accounts connected yet.</p>
    </div>

    <KCard
      v-for="acc in accountsStore.accounts"
      :key="acc.id"
      class="flex flex-col gap-3"
    >
      <div class="flex items-start justify-between gap-2">
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="text-[13px] font-semibold truncate text-[var(--k-text-primary)]">
              {{ acc.display_name }}
            </span>
            <KBadge variant="accent">{{ credentialLabel(acc) }}</KBadge>
          </div>
          <div class="text-[12px] text-[var(--k-text-muted)] truncate mt-0.5">
            {{ acc.email }}
          </div>
        </div>
        <KConfirmButton
          label="Remove"
          confirm-label="Remove?"
          @confirm="onRemoveAccount(acc.id)"
        >
          <template #icon>
            <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
          </template>
        </KConfirmButton>
      </div>

      <div class="flex flex-col gap-1.5 pt-2.5 border-t border-[var(--k-border-subtle)]">
        <label class="text-[11px] font-medium text-[var(--k-text-muted)]">
          Display Name
        </label>
        <div class="flex gap-2">
          <KInput
            v-model="nameDrafts[acc.id]"
            placeholder="Your display name"
            class="flex-1"
          />
          <KButton variant="secondary" size="sm" @click="onSaveDisplayName(acc.id)">
            Save
          </KButton>
        </div>
        <span
          v-if="savedNameId === acc.id"
          class="inline-flex items-center gap-1 text-[11px] text-[var(--k-success)]"
        >
          <CheckCircle2 class="w-3 h-3" />
          Display name updated
        </span>
      </div>

      <div
        v-if="acc.auth_kind === 'imap_password'"
        class="flex flex-col gap-1.5 pt-2.5 border-t border-[var(--k-border-subtle)]"
      >
        <label class="text-[11px] font-medium text-[var(--k-text-muted)]">
          Update App Password
        </label>
        <div class="flex gap-2">
          <KInput
            v-model="passwordDrafts[acc.id]"
            type="password"
            placeholder="Enter new password / app password"
            class="flex-1"
          />
          <KButton
            variant="secondary"
            size="sm"
            :disabled="pwBusyId === acc.id"
            @click="onUpdatePassword(acc.id)"
          >
            <Loader2 v-if="pwBusyId === acc.id" class="w-3 h-3 animate-spin" />
            <span>Update</span>
          </KButton>
        </div>
        <span
          v-if="savedPwId === acc.id"
          class="inline-flex items-center gap-1 text-[11px] text-[var(--k-success)]"
        >
          <CheckCircle2 class="w-3 h-3" />
          Password updated
        </span>
        <span v-if="pwError[acc.id]" class="text-[11px] text-[var(--k-danger-solid)]">
          {{ pwError[acc.id] }}
        </span>
      </div>

      <div class="flex flex-col gap-1.5 pt-2.5 border-t border-[var(--k-border-subtle)]">
        <label class="text-[11px] font-medium text-[var(--k-text-muted)]">
          Signature
        </label>
        <textarea
          v-model="signatureDrafts[acc.id]"
          rows="2"
          placeholder="Optional signature appended to outgoing mail"
          class="w-full p-2 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] focus:border-[var(--k-accent)] outline-none text-[12px] text-[var(--k-text-primary)] resize-y"
        />
        <div class="flex items-center justify-end gap-2">
          <span
            v-if="savedSigId === acc.id"
            class="inline-flex items-center gap-1 text-[11px] text-[var(--k-success)]"
          >
            <CheckCircle2 class="w-3 h-3" />
            Saved
          </span>
          <KButton variant="secondary" size="sm" @click="onSaveSignature(acc.id)">
            Save signature
          </KButton>
        </div>
      </div>
    </KCard>
  </div>
</template>
