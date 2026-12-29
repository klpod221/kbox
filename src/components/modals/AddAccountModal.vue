<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { CheckCircle2, Eye, EyeOff, Loader2 } from "lucide-vue-next";
import { testAccountConnection } from "../../api/accounts";
import type { OAuthProvider, ProviderPreset } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
import { useCredentialsStore } from "../../stores/credentials";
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
const credentialsStore = useCredentialsStore();
const mailStore = useMailStore();
const uiStore = useUiStore();

const selectedProvider = ref<ProviderPreset | null>(null);
const authMode = ref<"oauth2" | "password">("oauth2");

const email = ref("");
const displayName = ref("");

// OAuth picker state
const selectedOAuthAppId = ref("__new__");
const newOAuthAppName = ref("");
const clientId = ref("");
const clientSecret = ref("");
const showClientSecret = ref(false);

// Password picker state
const selectedPasswordId = ref("__new__");
const password = ref("");
const savePasswordToCreds = ref(true);

const imapHost = ref("imap.gmail.com");
const imapPort = ref("993");
const imapTls = ref(true);
const smtpHost = ref("smtp.gmail.com");
const smtpPort = ref("465");
const smtpTls = ref(true);

const busy = ref(false);
const errorMsg = ref("");
const statusMsg = ref("");

const oauthProvider = computed<OAuthProvider | null>(() => {
  if (selectedProvider.value?.provider === "gmail") return "gmail";
  if (selectedProvider.value?.provider === "outlook") return "outlook";
  return null;
});

const matchingOAuthApps = computed(() => {
  const p = oauthProvider.value;
  if (!p) return [];
  return credentialsStore.oauthApps.filter((a) => a.provider === p);
});

const matchingPasswords = computed(() => {
  const p = selectedProvider.value?.provider;
  if (!p) return credentialsStore.savedPasswords;
  return credentialsStore.savedPasswords.filter(
    (item) => item.provider === p || item.provider === "custom",
  );
});

watch(
  () => props.open,
  async (isOpen) => {
    if (!isOpen) return;
    email.value = "";
    displayName.value = "";
    password.value = "";
    clientId.value = "";
    clientSecret.value = "";
    newOAuthAppName.value = "";
    savePasswordToCreds.value = true;
    errorMsg.value = "";
    statusMsg.value = "";
    busy.value = false;
    showClientSecret.value = false;

    if (accountsStore.presets.length === 0) {
      await accountsStore.loadPresets();
    }
    await credentialsStore.loadAll();

    const target = selectedProvider.value ?? accountsStore.presets[0];
    if (target) {
      selectPreset(target);
    }
  },
);

function selectPreset(preset: ProviderPreset) {
  selectedProvider.value = preset;
  imapHost.value = preset.imap_host;
  imapPort.value = String(preset.imap_port);
  imapTls.value = preset.imap_tls;
  smtpHost.value = preset.smtp_host;
  smtpPort.value = String(preset.smtp_port);
  smtpTls.value = preset.smtp_tls;
  errorMsg.value = "";
  statusMsg.value = "";

  if (preset.supports_oauth2) {
    authMode.value = "oauth2";
    const firstApp = credentialsStore.oauthApps.find(
      (a) => a.provider === preset.provider,
    );
    selectedOAuthAppId.value = firstApp ? firstApp.id : "__new__";
    newOAuthAppName.value = preset.provider === "gmail" ? "Gmail OAuth App" : "Outlook OAuth App";
  } else {
    authMode.value = "password";
  }

  const firstPw = credentialsStore.savedPasswords.find(
    (p) => p.provider === preset.provider,
  );
  selectedPasswordId.value = firstPw ? firstPw.id : "__new__";
}

function buildImapInput() {
  const usingSaved = selectedPasswordId.value !== "__new__";
  return {
    email: email.value.trim(),
    display_name: displayName.value.trim(),
    provider: selectedProvider.value?.provider ?? "custom",
    imap_host: imapHost.value.trim(),
    imap_port: Number(imapPort.value) || 993,
    imap_tls: imapTls.value,
    smtp_host: smtpHost.value.trim(),
    smtp_port: Number(smtpPort.value) || 465,
    smtp_tls: smtpTls.value,
    password: usingSaved ? "" : password.value,
    password_id: usingSaved ? selectedPasswordId.value : null,
    save_password_as:
      !usingSaved && savePasswordToCreds.value
        ? email.value.trim() || "App Password"
        : null,
  };
}

async function onTestConnection() {
  errorMsg.value = "";
  statusMsg.value = "";
  busy.value = true;
  try {
    const count = await testAccountConnection(buildImapInput());
    statusMsg.value = `Connected successfully (${count} folders found).`;
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
  } finally {
    busy.value = false;
  }
}

async function onSubmitImap() {
  errorMsg.value = "";
  statusMsg.value = "";
  const usingSaved = selectedPasswordId.value !== "__new__";
  if (!email.value.trim() || (!usingSaved && !password.value)) {
    errorMsg.value = "Email and password/app password are required.";
    return;
  }
  busy.value = true;
  try {
    await accountsStore.addImapAccount(buildImapInput());
    await credentialsStore.loadAll();
    busy.value = false;
    emit("update:open", false);
    void accountsStore.syncActiveAccount().then(() => mailStore.loadMessages());
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err);
    busy.value = false;
  }
}

async function onSubmitOAuth() {
  errorMsg.value = "";
  statusMsg.value = "";
  const provider = oauthProvider.value;
  if (!provider) return;

  const usingSaved = selectedOAuthAppId.value !== "__new__";
  if (!email.value.trim()) {
    errorMsg.value = "Email address is required.";
    return;
  }
  if (!usingSaved && !clientId.value.trim()) {
    errorMsg.value = "OAuth Client ID is required.";
    return;
  }

  busy.value = true;
  statusMsg.value = "Waiting for browser authorization...";
  try {
    await accountsStore.startOAuthAccount({
      email: email.value.trim(),
      display_name: displayName.value.trim(),
      provider,
      oauth_app_id: usingSaved ? selectedOAuthAppId.value : null,
      client_id: usingSaved ? "" : clientId.value.trim(),
      client_secret: usingSaved ? undefined : clientSecret.value.trim() || undefined,
      save_app_name: usingSaved
        ? null
        : newOAuthAppName.value.trim() ||
          (provider === "gmail" ? "Gmail OAuth App" : "Outlook OAuth App"),
    });
    await uiStore.loadSettings();
    await credentialsStore.loadAll();
    busy.value = false;
    emit("update:open", false);
    void accountsStore.syncActiveAccount().then(() => mailStore.loadMessages());
  } catch (err) {
    statusMsg.value = "";
    errorMsg.value = err instanceof Error ? err.message : String(err);
    busy.value = false;
  }
}
</script>

<template>
  <KModal
    :open="props.open"
    title="Add Email Account"
    description="Sign in to your email account."
    max-width="560px"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex flex-col gap-4">
      <div class="flex flex-col gap-1.5">
        <label class="text-[12px] font-medium text-[var(--k-text-secondary)]">
          Provider
        </label>
        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="preset in accountsStore.presets"
            :key="preset.provider"
            type="button"
            class="px-2.5 h-[var(--k-control-sm)] rounded-[var(--k-radius-sm)] text-[12px] border cursor-pointer transition-colors"
            :class="
              selectedProvider?.provider === preset.provider
                ? 'bg-[var(--k-accent-bg)] border-[var(--k-accent-border)] text-[var(--k-text-primary)] font-medium'
                : 'bg-[var(--k-bg-tertiary)] border-[var(--k-border-subtle)] text-[var(--k-text-secondary)] hover:bg-[var(--k-surface-hover)]'
            "
            @click="selectPreset(preset)"
          >
            {{ preset.label }}
          </button>
        </div>
      </div>

      <div
        v-if="selectedProvider?.supports_oauth2"
        class="flex gap-1 p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)]"
      >
        <button
          type="button"
          class="flex-1 h-[var(--k-control-sm)] rounded-[var(--k-radius-sm)] text-[12px] cursor-pointer transition-colors"
          :class="
            authMode === 'oauth2'
              ? 'bg-[var(--k-accent)] text-[var(--k-accent-contrast)] font-medium'
              : 'text-[var(--k-text-secondary)] hover:text-[var(--k-text-primary)]'
          "
          @click="authMode = 'oauth2'"
        >
          OAuth2 (Recommended)
        </button>
        <button
          type="button"
          class="flex-1 h-[var(--k-control-sm)] rounded-[var(--k-radius-sm)] text-[12px] cursor-pointer transition-colors"
          :class="
            authMode === 'password'
              ? 'bg-[var(--k-accent)] text-[var(--k-accent-contrast)] font-medium'
              : 'text-[var(--k-text-secondary)] hover:text-[var(--k-text-primary)]'
          "
          @click="authMode = 'password'"
        >
          App Password / IMAP
        </button>
      </div>

      <div class="grid grid-cols-2 gap-3">
        <div class="flex flex-col gap-1">
          <label class="text-[12px] text-[var(--k-text-muted)]">Email Address</label>
          <KInput v-model="email" type="email" placeholder="you@example.com" />
        </div>
        <div class="flex flex-col gap-1">
          <label class="text-[12px] text-[var(--k-text-muted)]">Display Name</label>
          <KInput v-model="displayName" placeholder="Your Name" />
        </div>
      </div>

      <template v-if="authMode === 'oauth2' && selectedProvider?.supports_oauth2">
        <div v-if="matchingOAuthApps.length > 0" class="flex flex-col gap-1">
          <label class="text-[12px] text-[var(--k-text-muted)]">OAuth2 App</label>
          <select
            v-model="selectedOAuthAppId"
            class="h-[var(--k-control-md)] px-2.5 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] text-[13px] text-[var(--k-text-primary)] outline-none focus:border-[var(--k-accent)]"
          >
            <option v-for="app in matchingOAuthApps" :key="app.id" :value="app.id">
              {{ app.name }}
            </option>
            <option value="__new__">+ New OAuth2 App</option>
          </select>
        </div>

        <template v-if="selectedOAuthAppId === '__new__'">
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">App Name (saved for reuse)</label>
            <KInput v-model="newOAuthAppName" placeholder="e.g. Personal Gmail App" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">
              OAuth2 Client ID ({{ selectedProvider.label }})
            </label>
            <KInput
              v-model="clientId"
              placeholder="Paste your Desktop / Public OAuth2 Client ID"
            />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">
              {{ selectedProvider.provider === "gmail" ? "Client Secret" : "Client Secret (optional)" }}
            </label>
            <KInput
              v-model="clientSecret"
              :type="showClientSecret ? 'text' : 'password'"
              :placeholder="selectedProvider.provider === 'gmail' ? 'Required for Google OAuth2' : 'Optional'"
            >
              <template #suffix>
                <button
                  type="button"
                  class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
                  @click="showClientSecret = !showClientSecret"
                >
                  <EyeOff v-if="showClientSecret" class="w-3.5 h-3.5" />
                  <Eye v-else class="w-3.5 h-3.5" />
                </button>
              </template>
            </KInput>
          </div>
        </template>
      </template>

      <template v-else>
        <div v-if="matchingPasswords.length > 0" class="flex flex-col gap-1">
          <label class="text-[12px] text-[var(--k-text-muted)]">App Password</label>
          <select
            v-model="selectedPasswordId"
            class="h-[var(--k-control-md)] px-2.5 rounded-[var(--k-radius-md)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] text-[13px] text-[var(--k-text-primary)] outline-none focus:border-[var(--k-accent)]"
          >
            <option v-for="pw in matchingPasswords" :key="pw.id" :value="pw.id">
              {{ pw.name }} {{ pw.username_hint ? `(${pw.username_hint})` : "" }}
            </option>
            <option value="__new__">+ Enter new password</option>
          </select>
        </div>

        <template v-if="selectedPasswordId === '__new__'">
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">
              Password / App Password
            </label>
            <KInput v-model="password" type="password" placeholder="••••••••••••" />
          </div>
          <label class="inline-flex items-center gap-2 text-[12px] text-[var(--k-text-muted)] cursor-pointer select-none">
            <input
              v-model="savePasswordToCreds"
              type="checkbox"
              class="accent-[var(--k-accent)] cursor-pointer"
            />
            <span>Save to Credentials for reuse</span>
          </label>
        </template>

        <div class="grid grid-cols-[1fr_92px_auto] gap-2 items-end">
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">IMAP Host</label>
            <KInput v-model="imapHost" placeholder="imap.example.com" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">Port</label>
            <KInput v-model="imapPort" placeholder="993" />
          </div>
          <label class="h-[var(--k-control-md)] flex items-center gap-1.5 px-2 text-[12px] text-[var(--k-text-secondary)] cursor-pointer select-none">
            <input v-model="imapTls" type="checkbox" class="accent-[var(--k-accent)]" />
            TLS
          </label>
        </div>

        <div class="grid grid-cols-[1fr_92px_auto] gap-2 items-end">
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">SMTP Host</label>
            <KInput v-model="smtpHost" placeholder="smtp.example.com" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[12px] text-[var(--k-text-muted)]">Port</label>
            <KInput v-model="smtpPort" placeholder="465" />
          </div>
          <label class="h-[var(--k-control-md)] flex items-center gap-1.5 px-2 text-[12px] text-[var(--k-text-secondary)] cursor-pointer select-none">
            <input v-model="smtpTls" type="checkbox" class="accent-[var(--k-accent)]" />
            TLS
          </label>
        </div>
      </template>

      <div
        v-if="statusMsg"
        class="flex items-center gap-2 text-[12px] text-[var(--k-success)]"
      >
        <Loader2 v-if="busy" class="w-3.5 h-3.5 animate-spin shrink-0" />
        <CheckCircle2 v-else class="w-3.5 h-3.5 shrink-0" />
        <span>{{ statusMsg }}</span>
      </div>

      <div v-if="errorMsg" class="text-[12px] text-[var(--k-danger-solid)] break-words">
        {{ errorMsg }}
      </div>
    </div>

    <template #footer>
      <template v-if="authMode === 'oauth2' && selectedProvider?.supports_oauth2">
        <KButton variant="ghost" :disabled="busy" @click="emit('update:open', false)">
          Cancel
        </KButton>
        <KButton variant="primary" :disabled="busy" @click="onSubmitOAuth">
          <Loader2 v-if="busy" class="w-3.5 h-3.5 animate-spin" />
          <span>Sign in with {{ selectedProvider.provider === "gmail" ? "Google" : "Microsoft" }}</span>
        </KButton>
      </template>
      <template v-else>
        <KButton variant="secondary" :disabled="busy" @click="onTestConnection">
          Test Connection
        </KButton>
        <KButton variant="primary" :disabled="busy" @click="onSubmitImap">
          <Loader2 v-if="busy" class="w-3.5 h-3.5 animate-spin" />
          <span>Add Account</span>
        </KButton>
      </template>
    </template>
  </KModal>
</template>
