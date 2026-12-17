import { invoke } from "@tauri-apps/api/core";

/** In points from the top left of the main screen. */
export type Frame = { x: number; y: number; width: number; height: number };

export type Element = {
  id: number;
  depth: number;
  role: string;
  label: string;
  frame: Frame;
  onScreen: boolean;
};

/** Matches `ScreenTree` in `src-tauri/src/screen/mod.rs`. */
export type ScreenTree = {
  app: string;
  window: string;
  elements: Element[];
  truncated: boolean;
};

const MESSAGES: Record<string, string> = {
  noPermission:
    "The app that started Next Step (such as VS Code or Terminal) doesn't have the Accessibility permission. Turn it on in System Settings, then press Refresh.",
  noApp: "No app to read yet. Click another app, then press Refresh.",
  noWindow: "That app has no open window.",
  notResponding: "That app isn't responding. Try again in a moment.",
};

/** A plain message for an error from `readFrontWindow`. */
export function errorMessage(error: unknown): string {
  return MESSAGES[String(error)] ?? `Reading failed: ${String(error)}`;
}

/** Reads the front window of the last app that wasn't Next Step. */
export function readFrontWindow(): Promise<ScreenTree> {
  return invoke<ScreenTree>("read_front_window");
}
