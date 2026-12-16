import { invoke } from "@tauri-apps/api/core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { accessibilityGranted, openAccessibilitySettings } from "./permission";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("permission", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
  });

  it.each([true, false])("reports what macOS says: %s", async (granted) => {
    vi.mocked(invoke).mockResolvedValue(granted);

    expect(await accessibilityGranted()).toBe(granted);
    expect(invoke).toHaveBeenCalledExactlyOnceWith("accessibility_granted");
  });

  it("counts a failed check as not granted", async () => {
    vi.mocked(invoke).mockRejectedValue("no such command");

    expect(await accessibilityGranted()).toBe(false);
  });

  it("passes on a failure to open System Settings", async () => {
    vi.mocked(invoke).mockRejectedValue("couldn't open System Settings");

    await expect(openAccessibilitySettings()).rejects.toBe(
      "couldn't open System Settings",
    );
    expect(invoke).toHaveBeenCalledExactlyOnceWith(
      "open_accessibility_settings",
    );
  });
});
