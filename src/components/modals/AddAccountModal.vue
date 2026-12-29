<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { CheckCircle2, Eye, EyeOff, Loader2 } from "lucide-vue-next";
import { testAccountConnection } from "../../api/accounts";
import type { OAuthProvider, ProviderPreset } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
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
const mailStore = useMailStore();
const uiStore = useUiStore();

const selectedProvider = ref<ProviderPreset | null>(null);
const authMode = ref<"oauth2" | "password">("oauth2");

const email = ref("");
const displayName = ref("");
const password = ref("");
const clientId = ref("");
const clientSecret = ref("");
const showClientSecret = ref(false);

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

watch(
  () => props.open,
  async (isOpen) => {
    if (!isOpen) return;
    email.value = "";
    displayName.value = "";
    password.value = "";
    errorMsg.value = "";
    statusMsg.value = "";
    busy.value = false;
    showClientSecret.value = false;

    if (accountsStore.presets.length === 0) {
      await accountsStore.loadPresets();
    }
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
    if (preset.provider === "gmail") {
      clientId.value = uiStore.gmailClientId;
      clientSecret.value = uiStore.gmailClientSecret;
    } else {
      clientId.value = uiStore.outlookClientId;
      clientSecret.value = uiStore.outlookClientSecret;
    }
  } else {
    authMode.value = "password";
  }
}

function buildImapInput() {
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
    password: password.value,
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
  if (!email.value.trim() || !password.value) {
    errorMsg.value = "Email and password/app password are required.";
    return;
  }
  busy.value = true;
  try {
    await accountsStore.addImapAccount(buildImapInput());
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
  if (!email.value.trim() || !clientId.value.trim()) {
    errorMsg.value = "Email and OAuth Client ID are required.";
    return;
  }
  busy.value = true;
  statusMsg.value = "Waiting for browser authorization...";
  try {
    await accountsStore.startOAuthAccount({
      email: email.value.trim(),
      display_name: displayName.value.trim(),
      provider,
      client_id: clientId.value.trim(),
      client_secret: clientSecret.value.trim() || undefined,
    });
    await uiStore.loadSettings();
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

      <template v-else>
        <div class="flex flex-col gap-1">
          <label class="text-[12px] text-[var(--k-text-muted)]">
            Password / App Password
          </label>
          <KInput v-model="password" type="password" placeholder="••••••••••••" />
        </div>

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
