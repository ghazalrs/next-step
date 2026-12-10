import { getCurrentWindow } from "@tauri-apps/api/window";

/** Closes the strip's window, which quits the app. Wrapped so tests can mock it. */
export function closeWindow(): Promise<void> {
  return getCurrentWindow().close();
}
