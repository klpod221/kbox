<!-- Copyright (C) 2026 Bùi Thanh Xuân (klpod221) -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<script setup lang="ts">
import { reactive, ref, watch } from "vue";
import { CheckCircle2, ExternalLink, Eye, EyeOff, Loader2, Plus, Trash2 } from "lucide-vue-next";
import { checkForUpdates, openExternalUrl } from "../../api/settings";
import type { UpdateInfo } from "../../api/client";
import { useAccountsStore } from "../../stores/accounts";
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

type SettingsTab = "general" | "accounts" | "oauth" | "about";

const accountsStore = useAccountsStore();
const uiStore = useUiStore();

const tab = ref<SettingsTab>("general");
const signatureDrafts = reactive<Record<string, string>>({});
const passwordDrafts = reactive<Record<string, string>>({});
const savedSigId = ref<string | null>(null);
const savedPwId = ref<string | null>(null);
const pwBusyId = ref<string | null>(null);
const pwError = reactive<Record<string, string>>({});

const showGmailSecret = ref(false);
const showOutlookSecret = ref(false);

const checkingUpdate = ref(false);
const updateInfo = ref<UpdateInfo | null>(null);
const updateError = ref("");

const intervalOptions = [
  { label: "Manual", value: 0 },
  { label: "1 minute", value: 60 },
  { label: "3 minutes", value: 180 },
  { label: "5 minutes", value: 300 },
  { label: "15 minutes", value: 900 },
];

watch(
  () => props.open,
  (isOpen) => {
    if (!isOpen) return;
    updateError.value = "";
    savedSigId.value = null;
    savedPwId.value = null;
    for (const acc of accountsStore.accounts) {
      signatureDrafts[acc.id] = acc.signature;
      passwordDrafts[acc.id] = "";
      pwError[acc.id] = "";
    }
  },
);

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
}

async function onCheckUpdates() {
  checkingUpdate.value = true;
  updateError.value = "";
  updateInfo.value = null;
  try {
    updateInfo.value = await checkForUpdates();
  } catch (err) {
    updateError.value = err instanceof Error ? err.message : String(err);
  } finally {
    checkingUpdate.value = false;
  }
}

async function onSave() {
  await uiStore.saveSettings();
  emit("update:open", false);
}
</script>

<template>
  <KModal
    :open="props.open"
    title="Settings"
    max-width="580px"
    @update:open="emit('update:open', $event)"
  >
    <div class="flex flex-col gap-4">
      <div
        class="flex gap-1 p-1 rounded-[var(--k-radius-md)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)]"
      >
        <button
          v-for="item in (['general', 'accounts', 'oauth', 'about'] as const)"
          :key="item"
          type="button"
          class="flex-1 h-[var(--k-control-sm)] rounded-[var(--k-radius-sm)] text-[12px] capitalize cursor-pointer transition-colors"
          :class="
            tab === item
              ? 'bg-[var(--k-accent)] text-[var(--k-accent-contrast)] font-medium'
              : 'text-[var(--k-text-secondary)] hover:text-[var(--k-text-primary)]'
          "
          @click="tab = item"
        >
          {{ item }}
        </button>
      </div>

      <div v-if="tab === 'general'" class="flex flex-col gap-4">
        <div class="flex items-center justify-between gap-4">
          <span class="text-[13px] text-[var(--k-text-primary)]">Theme</span>
          <div class="flex gap-1.5">
            <KButton
              :variant="uiStore.theme === 'dark' ? 'primary' : 'secondary'"
              size="sm"
              @click="uiStore.applyTheme('dark')"
            >
              Dark
            </KButton>
            <KButton
              :variant="uiStore.theme === 'light' ? 'primary' : 'secondary'"
              size="sm"
              @click="uiStore.applyTheme('light')"
            >
              Light
            </KButton>
          </div>
        </div>

        <div class="flex items-center justify-between gap-4">
          <label class="text-[13px] text-[var(--k-text-primary)]" for="kbox-sync-interval">
            Auto-sync interval
          </label>
          <select
            id="kbox-sync-interval"
            v-model.number="uiStore.syncIntervalSecs"
            class="h-[var(--k-control-sm)] px-2.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-input)] border border-[var(--k-border-input)] text-[12px] text-[var(--k-text-primary)] outline-none focus:border-[var(--k-accent)]"
          >
            <option v-for="opt in intervalOptions" :key="opt.value" :value="opt.value">
              {{ opt.label }}
            </option>
          </select>
        </div>

        <div class="flex items-center justify-between gap-4">
          <span class="text-[13px] text-[var(--k-text-primary)]">Remote images</span>
          <div class="flex gap-1.5">
            <KButton
              :variant="uiStore.remoteImagesPolicy === 'block' ? 'primary' : 'secondary'"
              size="sm"
              @click="uiStore.remoteImagesPolicy = 'block'"
            >
              Block
            </KButton>
            <KButton
              :variant="uiStore.remoteImagesPolicy === 'allow' ? 'primary' : 'secondary'"
              size="sm"
              @click="uiStore.remoteImagesPolicy = 'allow'"
            >
              Always load
            </KButton>
          </div>
        </div>

        <label class="flex items-center justify-between gap-4 cursor-pointer select-none">
          <span class="text-[13px] text-[var(--k-text-primary)]">
            Run in background when closed (system tray)
          </span>
          <input
            v-model="uiStore.closeToTray"
            type="checkbox"
            class="w-4 h-4 accent-[var(--k-accent)] cursor-pointer"
          />
        </label>

        <label class="flex items-center justify-between gap-4 cursor-pointer select-none">
          <span class="text-[13px] text-[var(--k-text-primary)]">
            Desktop notifications for new mail
          </span>
          <input
            v-model="uiStore.notificationsEnabled"
            type="checkbox"
            class="w-4 h-4 accent-[var(--k-accent)] cursor-pointer"
          />
        </label>
      </div>

      <div v-else-if="tab === 'accounts'" class="flex flex-col gap-3">
        <div
          v-for="acc in accountsStore.accounts"
          :key="acc.id"
          class="p-3 rounded-[var(--k-radius-md)] bg-[var(--k-bg-tertiary)] border border-[var(--k-border-subtle)] flex flex-col gap-3"
        >
          <div class="flex items-center justify-between gap-2">
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span class="text-[13px] font-medium truncate text-[var(--k-text-primary)]">
                  {{ acc.display_name }}
                </span>
                <span
                  class="text-[10px] px-1.5 py-0.5 rounded-[var(--k-radius-sm)] bg-[var(--k-bg-secondary)] border border-[var(--k-border-subtle)] text-[var(--k-text-muted)] shrink-0"
                >
                  {{ acc.auth_kind === "imap_password" ? "App Password" : "OAuth2" }}
                </span>
              </div>
              <div class="text-[12px] text-[var(--k-text-muted)] truncate">
                {{ acc.email }}
              </div>
            </div>
            <KButton variant="ghost" size="sm" @click="onRemoveAccount(acc.id)">
              <Trash2 class="w-3.5 h-3.5 text-[var(--k-danger-solid)]" />
              <span>Remove</span>
            </KButton>
          </div>

          <div
            v-if="acc.auth_kind === 'imap_password'"
            class="flex flex-col gap-1.5 pt-2 border-t border-[var(--k-border-subtle)]"
          >
            <label class="text-[11px] text-[var(--k-text-muted)]">App Password</label>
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

          <div class="flex flex-col gap-1.5 pt-2 border-t border-[var(--k-border-subtle)]">
            <label class="text-[11px] text-[var(--k-text-muted)]">Signature</label>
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
        </div>

        <div
          v-if="accountsStore.accounts.length === 0"
          class="text-[13px] text-[var(--k-text-dim)] text-center py-6"
        >
          No accounts added yet.
        </div>

        <KButton
          variant="secondary"
          class="self-start"
          @click="uiStore.activeModal = 'add_account'"
        >
          <Plus class="w-3.5 h-3.5" />
          <span>Add Account</span>
        </KButton>
      </div>

      <div v-else-if="tab === 'oauth'" class="flex flex-col gap-4">
        <div class="flex flex-col gap-2">
          <div class="text-[12px] font-medium text-[var(--k-text-primary)]">Gmail</div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Client ID</label>
            <KInput v-model="uiStore.gmailClientId" placeholder="Optional" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Client Secret</label>
            <KInput
              v-model="uiStore.gmailClientSecret"
              :type="showGmailSecret ? 'text' : 'password'"
              placeholder="Optional"
            >
              <template #suffix>
                <button
                  type="button"
                  class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
                  @click="showGmailSecret = !showGmailSecret"
                >
                  <EyeOff v-if="showGmailSecret" class="w-3.5 h-3.5" />
                  <Eye v-else class="w-3.5 h-3.5" />
                </button>
              </template>
            </KInput>
          </div>
        </div>

        <div class="h-px bg-[var(--k-border-subtle)]" />

        <div class="flex flex-col gap-2">
          <div class="text-[12px] font-medium text-[var(--k-text-primary)]">
            Outlook / Microsoft 365
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Client ID</label>
            <KInput v-model="uiStore.outlookClientId" placeholder="Optional" />
          </div>
          <div class="flex flex-col gap-1">
            <label class="text-[11px] text-[var(--k-text-muted)]">Client Secret</label>
            <KInput
              v-model="uiStore.outlookClientSecret"
              :type="showOutlookSecret ? 'text' : 'password'"
              placeholder="Optional"
            >
              <template #suffix>
                <button
                  type="button"
                  class="cursor-pointer text-[var(--k-text-dim)] hover:text-[var(--k-text-primary)]"
                  @click="showOutlookSecret = !showOutlookSecret"
                >
                  <EyeOff v-if="showOutlookSecret" class="w-3.5 h-3.5" />
                  <Eye v-else class="w-3.5 h-3.5" />
                </button>
              </template>
            </KInput>
          </div>
        </div>
      </div>

      <div v-else class="flex flex-col gap-3 py-1">
        <div class="flex items-center justify-between">
          <div>
            <div class="text-[14px] font-semibold text-[var(--k-text-primary)]">KBox</div>
            <div class="text-[12px] text-[var(--k-text-muted)]">Version 0.1.0-pre.1</div>
          </div>
          <KButton variant="secondary" size="sm" :disabled="checkingUpdate" @click="onCheckUpdates">
            <Loader2 v-if="checkingUpdate" class="w-3.5 h-3.5 animate-spin" />
            <span>Check for Updates</span>
          </KButton>
        </div>

        <div
          v-if="updateInfo && !updateInfo.available"
          class="text-[12px] text-[var(--k-success)] flex items-center gap-1.5"
        >
          <CheckCircle2 class="w-3.5 h-3.5" />
          <span>You are up to date (v{{ updateInfo.currentVersion }}).</span>
        </div>

        <div
          v-if="updateInfo?.available"
          class="p-3 rounded-[var(--k-radius-md)] bg-[var(--k-accent-bg)] border border-[var(--k-accent-border)] flex items-center justify-between gap-3"
        >
          <span class="text-[12px] text-[var(--k-text-primary)]">
            New version available: <strong>v{{ updateInfo.latestVersion }}</strong>
          </span>
          <KButton variant="primary" size="sm" @click="openExternalUrl(updateInfo.releaseUrl)">
            <ExternalLink class="w-3.5 h-3.5" />
            <span>Download</span>
          </KButton>
        </div>

        <div v-if="updateError" class="text-[12px] text-[var(--k-text-muted)]">
          {{ updateError }}
        </div>
      </div>
    </div>

    <template #footer>
      <KButton variant="ghost" @click="emit('update:open', false)">Cancel</KButton>
      <KButton variant="primary" @click="onSave">Save</KButton>
    </template>
  </KModal>
</template>
