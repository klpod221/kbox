import { defineStore } from "pinia";
import { computed, ref } from "vue";
import {
  listAccounts,
  listFolders,
  type Account,
  type Folder,
} from "../api/tauri";

export const useAccountsStore = defineStore("accounts", () => {
  const accounts = ref<Account[]>([]);
  const activeAccountId = ref<string | null>(null);
  const folders = ref<Folder[]>([]);
  const activeFolderId = ref<string | null>(null);

  const activeAccount = computed(
    () => accounts.value.find((a) => a.id === activeAccountId.value) ?? null,
  );
  const activeFolder = computed(
    () => folders.value.find((f) => f.id === activeFolderId.value) ?? null,
  );

  async function loadAccounts() {
    accounts.value = await listAccounts();
    if (!activeAccountId.value && accounts.value.length > 0) {
      await selectAccount(accounts.value[0].id);
    }
  }

  async function selectAccount(accountId: string) {
    activeAccountId.value = accountId;
    folders.value = await listFolders(accountId);
    const inbox = folders.value.find((f) => f.role === "inbox") ?? folders.value[0];
    activeFolderId.value = inbox ? inbox.id : null;
  }

  function selectFolder(folderId: string) {
    activeFolderId.value = folderId;
  }

  return {
    accounts,
    activeAccountId,
    activeAccount,
    folders,
    activeFolderId,
    activeFolder,
    loadAccounts,
    selectAccount,
    selectFolder,
  };
});
