import { useEffect, useState } from "react";
import { primaryButton, secondaryButton } from "./buttons";
import { accessibilityGranted, openAccessibilitySettings } from "./permission";

export const CHECK_INTERVAL_MS = 1000;

/** What the strip says before Open Settings, after it, and if System Settings didn't open. */
const SENTENCES = {
  explain:
    "Next Step needs to see your screen to point things out. It never clicks for you.",
  opened: "Turn on Next Step in the list. Your Mac may ask for your password.",
  failed: "Open System Settings, then Privacy & Security, then Accessibility.",
};

type PermissionStateProps = {
  onGranted: () => void;
  onNotNow: () => void;
};

/**
 * State 2, Permission: explains why Next Step needs the macOS Accessibility permission
 * and opens the place to turn it on. While it shows, it checks once a second, so the
 * task carries on by itself once the user has turned the permission on.
 */
export function PermissionState({ onGranted, onNotNow }: PermissionStateProps) {
  const [sentence, setSentence] = useState<keyof typeof SENTENCES>("explain");

  useEffect(() => {
    let active = true;
    let timer = setTimeout(check, CHECK_INTERVAL_MS);

    // The next check is only scheduled once this one has answered, so they never overlap.
    async function check() {
      const granted = await accessibilityGranted();
      if (!active) return;
      if (granted) onGranted();
      else timer = setTimeout(check, CHECK_INTERVAL_MS);
    }

    return () => {
      active = false;
      clearTimeout(timer);
    };
  }, [onGranted]);

  async function handleOpenSettings() {
    try {
      await openAccessibilitySettings();
      setSentence("opened");
    } catch {
      setSentence("failed");
    }
  }

  return (
    <>
      <p role="status" className="min-w-0 flex-1">
        {SENTENCES[sentence]}
      </p>
      <button type="button" onClick={onNotNow} className={secondaryButton}>
        Not now
      </button>
      <button
        type="button"
        onClick={() => void handleOpenSettings()}
        autoFocus
        className={primaryButton}
      >
        Open Settings
      </button>
    </>
  );
}
