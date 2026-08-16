import { invoke } from "@tauri-apps/api/core";
import type { Settings } from "../types";

export function loadSettings(): Promise<Settings> {
  return invoke("load_settings");
}

export function saveSettings(settings: Settings): Promise<void> {
  return invoke("save_settings", { settings });
}
