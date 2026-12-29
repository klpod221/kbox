<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Eye, EyeOff, KeyRound, Pencil, Plus, ShieldCheck, Trash2 } from "lucide-vue-next";
import type {
  AccountProvider,
  OAuthAppMeta,
  OAuthProvider,
  SavedPasswordMeta,
} from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
import { useCredentialsStore } from "../../stores/credentials";
import KBadge from "../ui/KBadge.vue";
import KButton from "../ui/KButton.vue";
import KCard from "../ui/KCard.vue";
import KConfirmButton from "../ui/KConfirmButton.vue";
import KInput from "../ui/KInput.vue";
import KSectionHeader from "../ui/KSectionHeader.vue";
import KSelect from "../ui/KSelect.vue";

const oauthProviderOptions = [
  { label: "Gmail", value: "gmail" },
  { label: "Outlook / Microsoft 365", value: "outlook" },
];

const accountProviderOptions = [
  { label: "Gmail", value: "gmail" },
  { label: "Outlook", value: "outlook" },
  { label: "iCloud", value: "icloud" },
  { label: "Fastmail", value: "fastmail" },
  { label: "Zoho", value: "zoho" },
  { label: "Proton Bridge", value: "proton_bridge" },
  { label: "Custom", value: "custom" },
];

const credentialsStore = useCredentialsStore();
const accountsStore = useAccountsStore();

// OAuth2 App editor state
const showOAuthForm = ref(false);
const oauthEditId = ref<string | null>(null);
const oauthName = ref("");
const oauthProvider = ref<OAuthProvider>("gmail");
const oauthClientId = ref("");
const oauthClientSecret = ref("");
const showOAuthSecret = ref(false);
const oauthError = ref("");

// Saved Password editor state
const showPwForm = ref(false);
const pwEditId = ref<string | null>(null);
const pwName = ref("");
const pwHint = ref("");
const pwProvider = ref<AccountProvider>("gmail");
const pwValue = ref("");
const showPwValue = ref(false);
const pwError = ref("");

onMounted(() => {
  void credentialsStore.loadAll();
});

function maskClientId(cid: string): string {
  if (cid.length <= 18) return cid;
  return `${cid.slice(0, 10)}...${cid.slice(-8)}`;
}

function backendLabel(): string {
  if (credentialsStore.loadError) return "Error";
  if (!credentialsStore.vaultStatus) return "Loading...";
  return credentialsStore.vaultStatus.backend === "os_keychain"
    ? "OS Keychain"
    : "Local Keyfile";
}

function backendBadgeVariant(): "default" | "accent" | "success" | "danger" {
  if (credentialsStore.loadError) return "danger";
  if (!credentialsStore.vaultStatus) return "default";
  return "success";
}

function openNewOAuth() {
  oauthEditId.value = null;
  oauthName.value = "";
  oauthProvider.value = "gmail";
  oauthClientId.value = "";
  oauthClientSecret.value = "";
  showOAuthSecret.value = false;
  oauthError.value = "";
  showOAuthForm.value = true;
}

function openEditOAuth(app: OAuthAppMeta) {
  oauthEditId.value = app.id;
  oauthName.value = app.name;
  oauthProvider.value = app.provider;
  oauthClientId.value = app.client_id;
  oauthClientSecret.value = "";
  showOAuthSecret.value = false;
  oauthError.value = "";
  showOAuthForm.value = true;
}

async function onSaveOAuth() {
  oauthError.value = "";
  if (!oauthName.value.trim() || !oauthClientId.value.trim()) {
    oauthError.value = "Name and Client ID are required.";
    return;
  }
  try {
    await credentialsStore.saveOAuthApp({
      id: oauthEditId.value,
      name: oauthName.value.trim(),
      provider: oauthProvider.value,
      client_id: oauthClientId.value.trim(),
      client_secret: oauthClientSecret.value.trim() || null,
    });
    showOAuthForm.value = false;
  } catch (err) {
    oauthError.value = err instanceof Error ? err.message : String(err);
  }
}

async function onDeleteOAuth(id: string) {
  await credentialsStore.removeOAuthApp(id);
  await accountsStore.loadAccounts();
}

function openNewPw() {
  pwEditId.value = null;
  pwName.value = "";
  pwHint.value = "";
  pwProvider.value = "gmail";
  pwValue.value = "";
  showPwValue.value = false;
  pwError.value = "";
  showPwForm.value = true;
}

function openEditPw(entry: SavedPasswordMeta) {
  pwEditId.value = entry.id;
  pwName.value = entry.name;
  pwHint.value = entry.username_hint;
  pwProvider.value = entry.provider;
  pwValue.value = "";
  showPwValue.value = false;
  pwError.value = "";
  showPwForm.value = true;
}

async function onSavePw() {
  pwError.value = "";
  if (!pwName.value.trim()) {
    pwError.value = "Name is required.";
    return;
  }
  if (!pwEditId.value && !pwValue.value) {
    pwError.value = "Password is required.";
    return;
  }
  try {
    await credentialsStore.savePassword({
      id: pwEditId.value,
      name: pwName.value.trim(),
      username_hint: pwHint.value.trim(),
      provider: pwProvider.value,
      password: pwValue.value || null,
    });
    showPwForm.value = false;
  } catch (err) {
    pwError.value = err instanceof Error ? err.message : String(err);
  }
}

async function onDeletePw(id: string) {
  await credentialsStore.removePassword(id);
  await accountsStore.loadAccounts();
}
</script>

<template>
  <div class="flex flex-col gap-5">
    <KSectionHeader
      title="Credentials & Vault"
      description="Store reusable OAuth2 apps and app passwords for adding accounts faster."
    >
      <template #icon>
        <KeyRound class="w-4 h-4" />
      </template>
    </KSectionHeader>

    <KCard class="flex items-center justify-between gap-4">
      <div class="flex items-center gap-2.5 min-w-0">
        <ShieldCheck
          class="w-4 h-4 shrink-0"
          :class="
            credentialsStore.loadError
              ? 'text-[var(--k-danger-solid)]'
              : 'text-[var(--k-success)]'
          "
        />
        <div class="min-w-0">
          <div class="text-[13px] font-medium text-[var(--k-text-primary)]">
            Vault Status
          </div>
          <div
            v-if="credentialsStore.loadError"
            class="text-[12px] text-[var(--k-danger-solid)] break-words"
          >
            {{ credentialsStore.loadError }}
          </div>
          <div v-else class="text-[12px] text-[var(--k-text-muted)]">
            {{ credentialsStore.vaultStatus?.oauth_app_count ?? 0 }} OAuth apps ·
            {{ credentialsStore.vaultStatus?.saved_password_count ?? 0 }} app passwords ·
            {{ credentialsStore.vaultStatus?.account_secret_count ?? 0 }} encrypted entries
          </div>
        </div>
      </div>
      <KBadge :variant="backendBadgeVariant()">{{ backendLabel() }}</KBadge>
    </KCard>

    <!-- OAuth2 Apps Section -->
    <div class="flex flex-col gap-2.5">
      <div class="flex items-center justify-between">
        <span class="text-[13px] font-semibold text-[var(--k-text-primary)]">
          OAuth2 Apps
        </span>
        <KButton variant="secondary" size="sm" @click="openNewOAuth">
          <Plus class="w-3.5 h-3.5" />
          <span>Add OAuth2 App</span>
        </KButton>
      </div>

      <KCard v-if="showOAuthForm" class="flex flex-col gap-3 border-[var(--k-accent-border)]">
        <div class="grid grid-cols-2 gap-2.5">
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Name</label>
            <KInput v-model="oauthName" placeholder="e.g. Personal Gmail" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Provider</label>
            <KSelect
              :model-value="oauthProvider"
              :options="oauthProviderOptions"
              @update:model-value="oauthProvider = $event as OAuthProvider"
            />
          </div>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[11px] text-[var(--k-text-muted)]">Client ID</label>
          <KInput v-model="oauthClientId" placeholder="OAuth2 Client ID" />
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[11px] text-[var(--k-text-muted)]">
            {{
              oauthEditId
                ? "Client Secret (leave empty to keep existing)"
                : "Client Secret"
            }}
          </label>
          <KInput
            v-model="oauthClientSecret"
            :type="showOAuthSecret ? 'text' : 'password'"
            placeholder="Client Secret"
          >
            <template #suffix>
              <button
                type="button"
                class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
                @click="showOAuthSecret = !showOAuthSecret"
              >
                <EyeOff v-if="showOAuthSecret" class="w-3.5 h-3.5" />
                <Eye v-else class="w-3.5 h-3.5" />
              </button>
            </template>
          </KInput>
        </div>

        <div v-if="oauthError" class="text-[12px] text-[var(--k-danger-solid)]">
          {{ oauthError }}
        </div>

        <div class="flex justify-end gap-2">
          <KButton variant="ghost" size="sm" @click="showOAuthForm = false">Cancel</KButton>
          <KButton variant="primary" size="sm" @click="onSaveOAuth">Save App</KButton>
        </div>
      </KCard>

      <div
        v-if="credentialsStore.oauthApps.length === 0 && !showOAuthForm"
        class="p-4 rounded-[var(--k-radius-md)] border border-dashed border-[var(--k-border-strong)] text-[12px] text-[var(--k-text-dim)] text-center"
      >
        No OAuth2 apps saved yet.
      </div>

      <KCard
        v-for="app in credentialsStore.oauthApps"
        :key="app.id"
        class="flex items-center justify-between gap-3"
      >
        <div class="min-w-0 flex flex-col gap-1">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="text-[13px] font-medium text-[var(--k-text-primary)] truncate">
              {{ app.name }}
            </span>
            <KBadge variant="accent">
              {{ app.provider === "gmail" ? "Gmail" : "Outlook" }}
            </KBadge>
            <KBadge>{{ app.usage_count }} account{{ app.usage_count === 1 ? "" : "s" }}</KBadge>
            <KBadge v-if="app.has_secret" variant="success">Secret saved</KBadge>
          </div>
          <span class="text-[11px] font-mono text-[var(--k-text-dim)] truncate">
            {{ maskClientId(app.client_id) }}
          </span>
        </div>
        <div class="flex items-center gap-1 shrink-0">
          <KButton variant="ghost" size="sm" @click="openEditOAuth(app)">
            <Pencil class="w-3.5 h-3.5" />
            <span>Edit</span>
          </KButton>
          <KConfirmButton @confirm="onDeleteOAuth(app.id)">
            <template #icon>
              <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
            </template>
          </KConfirmButton>
        </div>
      </KCard>
    </div>

    <!-- App Passwords Section -->
    <div class="flex flex-col gap-2.5">
      <div class="flex items-center justify-between">
        <span class="text-[13px] font-semibold text-[var(--k-text-primary)]">
          App Passwords
        </span>
        <KButton variant="secondary" size="sm" @click="openNewPw">
          <Plus class="w-3.5 h-3.5" />
          <span>Add App Password</span>
        </KButton>
      </div>

      <KCard v-if="showPwForm" class="flex flex-col gap-3 border-[var(--k-accent-border)]">
        <div class="grid grid-cols-2 gap-2.5">
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Name</label>
            <KInput v-model="pwName" placeholder="e.g. Fastmail Work" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Provider</label>
            <KSelect
              :model-value="pwProvider"
              :options="accountProviderOptions"
              @update:model-value="pwProvider = $event as AccountProvider"
            />
          </div>
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[11px] text-[var(--k-text-muted)]">
            Email / Username Hint (optional)
          </label>
          <KInput v-model="pwHint" placeholder="you@example.com" />
        </div>

        <div class="flex flex-col gap-1">
          <label class="text-[11px] text-[var(--k-text-muted)]">
            {{ pwEditId ? "Password (leave empty to keep existing)" : "Password / App Password" }}
          </label>
          <KInput
            v-model="pwValue"
            :type="showPwValue ? 'text' : 'password'"
            placeholder="••••••••••••"
          >
            <template #suffix>
              <button
                type="button"
                class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
                @click="showPwValue = !showPwValue"
              >
                <EyeOff v-if="showPwValue" class="w-3.5 h-3.5" />
                <Eye v-else class="w-3.5 h-3.5" />
              </button>
            </template>
          </KInput>
        </div>

        <div v-if="pwError" class="text-[12px] text-[var(--k-danger-solid)]">
          {{ pwError }}
        </div>

        <div class="flex justify-end gap-2">
          <KButton variant="ghost" size="sm" @click="showPwForm = false">Cancel</KButton>
          <KButton variant="primary" size="sm" @click="onSavePw">Save Password</KButton>
        </div>
      </KCard>

      <div
        v-if="credentialsStore.savedPasswords.length === 0 && !showPwForm"
        class="p-4 rounded-[var(--k-radius-md)] border border-dashed border-[var(--k-border-strong)] text-[12px] text-[var(--k-text-dim)] text-center"
      >
        No app passwords saved yet.
      </div>

      <KCard
        v-for="entry in credentialsStore.savedPasswords"
        :key="entry.id"
        class="flex items-center justify-between gap-3"
      >
        <div class="min-w-0 flex flex-col gap-1">
          <div class="flex items-center gap-2 flex-wrap">
            <span class="text-[13px] font-medium text-[var(--k-text-primary)] truncate">
              {{ entry.name }}
            </span>
            <KBadge>{{ entry.provider }}</KBadge>
            <KBadge>{{ entry.usage_count }} account{{ entry.usage_count === 1 ? "" : "s" }}</KBadge>
          </div>
          <span v-if="entry.username_hint" class="text-[11px] text-[var(--k-text-dim)] truncate">
            {{ entry.username_hint }}
          </span>
        </div>
        <div class="flex items-center gap-1 shrink-0">
          <KButton variant="ghost" size="sm" @click="openEditPw(entry)">
            <Pencil class="w-3.5 h-3.5" />
            <span>Edit</span>
          </KButton>
          <KConfirmButton @confirm="onDeletePw(entry.id)">
            <template #icon>
              <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
            </template>
          </KConfirmButton>
        </div>
      </KCard>
    </div>
  </div>
</template>
