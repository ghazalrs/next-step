import { invoke } from "@tauri-apps/api/core";

/**
 * Whether the user has given Next Step the macOS Accessibility permission. Never prompts.
 * A failed check counts as "no", so the user is shown a way forward.
 */
export async function accessibilityGranted(): Promise<boolean> {
  try {
    return await invoke<boolean>("accessibility_granted");
  } catch {
    return false;
  }
}

/**
 * Asks macOS for the permission and opens the Accessibility list in System Settings.
 * Rejects if System Settings couldn't be opened.
 */
export function openAccessibilitySettings(): Promise<void> {
  return invoke("open_accessibility_settings");
}
