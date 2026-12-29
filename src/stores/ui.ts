import { defineStore } from "pinia";
import { ref } from "vue";
import { getAppSettings, saveAppSettings } from "../api/tauri";

export type ActiveModal = "add_account" | "compose" | "settings" | null;

export const useUiStore = defineStore("ui", () => {
  const theme = ref<"dark" | "light">("dark");
  const syncIntervalSecs = ref(180);
  const activeModal = ref<ActiveModal>(null);

  const folderWidth = ref(216);
  const listWidth = ref(340);

  const searchQuery = ref("");
  const filterUnread = ref(false);
  const filterStarred = ref(false);
  const filterAttachments = ref(false);

  const syncStatus = ref("Idle");

  function applyTheme(next: "dark" | "light") {
    theme.value = next;
    document.documentElement.dataset.theme = next;
  }

  async function loadSettings() {
    const settings = await getAppSettings();
    applyTheme(settings.theme === "light" ? "light" : "dark");
    syncIntervalSecs.value = settings.sync_interval_secs;
  }

  async function toggleTheme() {
    const next = theme.value === "dark" ? "light" : "dark";
    applyTheme(next);
    await saveAppSettings({
      theme: next,
      sync_interval_secs: syncIntervalSecs.value,
    });
  }

  return {
    theme,
    syncIntervalSecs,
    activeModal,
    folderWidth,
    listWidth,
    searchQuery,
    filterUnread,
    filterStarred,
    filterAttachments,
    syncStatus,
    applyTheme,
    loadSettings,
    toggleTheme,
  };
});
