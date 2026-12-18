import { invoke } from "@tauri-apps/api/core";
import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Inspector } from "./Inspector";
import type { ScreenTree } from "./screen";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

// Made up, never copied from a real screen.
const TREE: ScreenTree = {
  app: "Example App",
  window: "Garden plans",
  truncated: false,
  elements: [
    {
      id: 1,
      depth: 0,
      area: "menu",
      role: "row",
      label: "Tulips",
      frame: { x: 20.4, y: 40, width: 195, height: 30 },
      onScreen: true,
    },
    {
      id: 2,
      depth: 1,
      area: "window",
      role: "switch",
      label: "",
      frame: { x: 180, y: 45, width: 36, height: 16 },
      onScreen: false,
    },
  ],
};

async function refresh() {
  const user = userEvent.setup();
  const view = render(<Inspector />);
  await user.click(screen.getByRole("button", { name: "Refresh" }));
  return { user, view };
}

const status = () => screen.getByRole("status").textContent;

describe("Inspector", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset().mockResolvedValue(TREE);
  });

  it("reads nothing until Refresh is pressed", () => {
    render(<Inspector />);

    expect(invoke).not.toHaveBeenCalled();
    expect(screen.queryByRole("table")).not.toBeInTheDocument();
    expect(status()).toContain("press Refresh");
  });

  it("shows the app, the window and every element", async () => {
    await refresh();

    expect(invoke).toHaveBeenCalledExactlyOnceWith("read_screen");
    expect(status()).toMatch(
      /^Example App · Garden plans · 2 elements · \d+ ms$/,
    );
    const [, row, toggle] = screen.getAllByRole("row");
    const cells = (element: HTMLElement) =>
      within(element)
        .getAllByRole("cell")
        .map((cell) => cell.textContent);
    expect(cells(row!)).toEqual([
      "1",
      "menu",
      "row",
      "Tulips",
      "20, 40, 195 × 30",
    ]);
    expect(cells(toggle!)).toEqual([
      "2",
      "window",
      "switch",
      "no label",
      "180, 45, 36 × 16 (not on screen)",
    ]);
    expect(row).not.toHaveClass("off-screen");
    expect(toggle).toHaveClass("off-screen");
  });

  it("says when no window is open, or the window has no title", async () => {
    vi.mocked(invoke).mockResolvedValue({ ...TREE, window: null });
    const { user } = await refresh();
    expect(status()).toContain("Example App · No open window · 2 elements");

    vi.mocked(invoke).mockResolvedValue({ ...TREE, window: "" });
    await user.click(screen.getByRole("button", { name: "Refresh" }));
    expect(status()).toContain("Example App · Untitled window · 2 elements");
  });

  it("says when the result was cut short", async () => {
    vi.mocked(invoke).mockResolvedValue({ ...TREE, truncated: true });
    await refresh();

    expect(status()).toContain("cut short");
  });

  it.each([
    ["noPermission", "Accessibility permission"],
    ["noApp", "No app to read yet"],
    ["notResponding", "isn't responding"],
    ["something else", "Reading failed: something else"],
  ])("explains the error %s, and drops the old result", async (error, text) => {
    const { user } = await refresh();
    vi.mocked(invoke).mockRejectedValue(error);

    await user.click(screen.getByRole("button", { name: "Refresh" }));

    expect(status()).toContain(text);
    expect(screen.queryByRole("table")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Refresh" })).toBeEnabled();
  });

  describe("Refresh in 3 seconds", () => {
    beforeEach(() => void vi.useFakeTimers());
    afterEach(() => void vi.useRealTimers());

    const buttons = () => screen.getAllByRole("button");
    const later = () =>
      screen.getByRole("button", { name: "Refresh in 3 seconds" });

    it("waits, then reads once, with both buttons off until it's done", async () => {
      let finish: (tree: ScreenTree) => void = () => {};
      vi.mocked(invoke).mockReturnValue(
        new Promise<ScreenTree>((resolve) => (finish = resolve)),
      );
      render(<Inspector />);

      fireEvent.click(later());
      expect(status()).toContain("Open a menu now");
      act(() => void vi.advanceTimersByTime(2999));
      expect(invoke).not.toHaveBeenCalled();
      expect(buttons()).toHaveLength(2);
      for (const button of buttons()) expect(button).toBeDisabled();

      act(() => void vi.advanceTimersByTime(1));
      expect(invoke).toHaveBeenCalledExactlyOnceWith("read_screen");
      for (const button of buttons()) expect(button).toBeDisabled();

      await act(async () => finish(TREE));
      expect(status()).toContain("Garden plans");
      for (const button of buttons()) expect(button).toBeEnabled();
    });

    it("reads nothing if the inspector closes first", () => {
      const view = render(<Inspector />);
      fireEvent.click(later());
      view.unmount();
      vi.advanceTimersByTime(5000);
      expect(invoke).not.toHaveBeenCalled();
    });
  });

  it("has no accessibility violations", async () => {
    const { view } = await refresh();

    const results = await axe.run(view.container, {
      // jsdom has no layout, so axe can't compute contrast.
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations.map(({ id, help }) => `${id}: ${help}`)).toEqual(
      [],
    );
  });
});
