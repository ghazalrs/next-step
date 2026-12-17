import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { accessibilityGranted, openAccessibilitySettings } from "./permission";
import { CHECK_INTERVAL_MS } from "./PermissionState";
import { Strip } from "./Strip";
import { closeWindow } from "./window";

vi.mock("./window", () => ({
  closeWindow: vi.fn(() => Promise.resolve()),
}));

vi.mock("./permission", () => ({
  accessibilityGranted: vi.fn(),
  openAccessibilitySettings: vi.fn(),
}));

beforeEach(() => {
  vi.mocked(accessibilityGranted).mockReset().mockResolvedValue(true);
  vi.mocked(openAccessibilitySettings).mockReset().mockResolvedValue();
});

function setup() {
  const user = userEvent.setup();
  const view = render(<Strip />);
  const input = () =>
    screen.getByRole("textbox", { name: "What would you like to do?" });
  const startButton = () => screen.getByRole("button", { name: "Start" });
  return { user, view, input, startButton };
}

/** Runs axe on the rendered strip and returns readable violations. */
async function accessibilityViolations(container: HTMLElement) {
  const results = await axe.run(container, {
    // jsdom has no layout or rendering, so axe can't compute contrast here;
    // contrast is checked by hand (see validation.md).
    rules: { "color-contrast": { enabled: false } },
  });
  return results.violations.map(
    (violation) => `${violation.id}: ${violation.help}`,
  );
}

describe("Strip", () => {
  beforeEach(() => {
    vi.mocked(closeWindow).mockClear();
  });

  it("is a region named Next Step with a focused, labelled goal box, Start and Close", () => {
    const { input, startButton } = setup();

    expect(
      screen.getByRole("region", { name: "Next Step" }),
    ).toBeInTheDocument();
    expect(input()).toHaveFocus();
    expect(input()).toHaveAttribute(
      "placeholder",
      "What would you like to do?",
    );
    expect(input()).toHaveAttribute("maxLength", "200");
    expect(startButton()).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: "Close Next Step" }),
    ).toBeInTheDocument();
  });

  it("keeps Start disabled for empty and space-only input", async () => {
    const { user, input, startButton } = setup();

    expect(startButton()).toBeDisabled();

    await user.type(input(), "   ");
    expect(startButton()).toBeDisabled();

    await user.keyboard("{Enter}");
    expect(screen.queryByRole("status")).not.toBeInTheDocument();
    expect(input()).toBeInTheDocument();
  });

  it("shows 'Working out the steps' with the trimmed goal after pressing Enter", async () => {
    const { user, input } = setup();

    await user.type(input(), "  change my wallpaper  {Enter}");

    // toHaveTextContent normalises whitespace, so compare the raw text to catch untrimmed goals.
    expect(screen.getByRole("status").textContent).toBe(
      "Working out the steps for “change my wallpaper”",
    );
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Cancel" })).toHaveFocus();
  });

  it("shows 'Working out the steps' after clicking Start", async () => {
    const { user, input, startButton } = setup();

    await user.type(input(), "attach a photo to an email");
    await user.click(startButton());

    expect(screen.getByRole("status")).toHaveTextContent(
      "Working out the steps for “attach a photo to an email”",
    );
  });

  it("only offers Close in the Ask state", async () => {
    const { user, input } = setup();

    await user.type(input(), "install Zoom{Enter}");

    expect(
      screen.queryByRole("button", { name: "Close Next Step" }),
    ).not.toBeInTheDocument();
  });

  it("returns to an empty, focused goal box after Cancel", async () => {
    const { user, input } = setup();

    await user.type(input(), "install Zoom{Enter}");
    await user.click(screen.getByRole("button", { name: "Cancel" }));

    expect(input()).toHaveValue("");
    expect(input()).toHaveFocus();
  });

  it("closes the window from the close button", async () => {
    const { user } = setup();

    await user.click(screen.getByRole("button", { name: "Close Next Step" }));

    expect(closeWindow).toHaveBeenCalledOnce();
  });

  it("has no accessibility violations in the Ask state", async () => {
    const { view } = setup();

    expect(await accessibilityViolations(view.container)).toEqual([]);
  });

  it("has no accessibility violations in the 'Working out the steps' state", async () => {
    const { user, view, input } = setup();

    await user.type(input(), "change my wallpaper{Enter}");

    expect(await accessibilityViolations(view.container)).toEqual([]);
  });
});

describe("Strip without the Accessibility permission", () => {
  const EXPLAIN =
    "Next Step needs to see your screen to point things out. It never clicks for you.";
  const TURN_ON =
    "Turn on Next Step in the list. Your Mac may ask for your password.";

  beforeEach(() => {
    vi.mocked(accessibilityGranted).mockResolvedValue(false);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  /** Types a goal and starts it, which leads to the Permission state. */
  async function setupPermission() {
    const strip = setup();
    await strip.user.type(strip.input(), "change my wallpaper{Enter}");
    const openSettings = () =>
      screen.getByRole("button", { name: "Open Settings" });
    return { ...strip, openSettings };
  }

  /** The same, with a clock the test moves by hand. */
  async function setupWithFakeClock() {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const strip = await setupPermission();
    vi.mocked(accessibilityGranted).mockClear();
    return strip;
  }

  const passTime = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

  it("doesn't check or ask before Start", () => {
    setup();

    expect(accessibilityGranted).not.toHaveBeenCalled();
    expect(openAccessibilitySettings).not.toHaveBeenCalled();
  });

  it("explains why after Start, with Not now and a focused Open Settings", async () => {
    const { openSettings } = await setupPermission();

    expect(screen.getByRole("status")).toHaveTextContent(EXPLAIN);
    expect(
      screen.getAllByRole("button").map((button) => button.textContent),
    ).toEqual(["Not now", "Open Settings"]);
    expect(openSettings()).toHaveFocus();
    expect(openAccessibilitySettings).not.toHaveBeenCalled();
  });

  it("opens Settings once, then says what to turn on and keeps focus", async () => {
    const { user, openSettings } = await setupPermission();

    await user.click(openSettings());

    expect(openAccessibilitySettings).toHaveBeenCalledOnce();
    expect(screen.getByRole("status")).toHaveTextContent(TURN_ON);
    expect(openSettings()).toHaveFocus();
  });

  it("says where to go if Settings can't be opened", async () => {
    vi.mocked(openAccessibilitySettings).mockRejectedValue("couldn't open");
    const { user, openSettings } = await setupPermission();

    await user.click(openSettings());

    expect(screen.getByRole("status")).toHaveTextContent(
      "Open System Settings, then Privacy & Security, then Accessibility.",
    );
  });

  it("carries on with the typed goal once the permission is turned on", async () => {
    await setupWithFakeClock();

    await passTime(CHECK_INTERVAL_MS * 2);
    expect(screen.getByRole("status")).toHaveTextContent(EXPLAIN);

    vi.mocked(accessibilityGranted).mockResolvedValue(true);
    await passTime(CHECK_INTERVAL_MS);

    expect(screen.getByRole("status")).toHaveTextContent(
      "Working out the steps for “change my wallpaper”",
    );
  });

  it("stops checking once it has been granted", async () => {
    await setupWithFakeClock();
    vi.mocked(accessibilityGranted).mockResolvedValue(true);
    await passTime(CHECK_INTERVAL_MS);
    vi.mocked(accessibilityGranted).mockClear();

    await passTime(CHECK_INTERVAL_MS * 5);

    expect(accessibilityGranted).not.toHaveBeenCalled();
  });

  it("returns to an empty, focused goal box after Not now, and stops checking", async () => {
    const { input } = await setupWithFakeClock();

    act(() => screen.getByRole("button", { name: "Not now" }).click());
    vi.mocked(accessibilityGranted).mockClear();
    await passTime(CHECK_INTERVAL_MS * 5);

    expect(input()).toHaveValue("");
    expect(input()).toHaveFocus();
    expect(accessibilityGranted).not.toHaveBeenCalled();
  });

  it("ignores a check that answers after Not now", async () => {
    const { input } = await setupWithFakeClock();
    let answer!: (granted: boolean) => void;
    vi.mocked(accessibilityGranted).mockReturnValue(
      new Promise((resolve) => (answer = resolve)),
    );
    await passTime(CHECK_INTERVAL_MS);

    act(() => screen.getByRole("button", { name: "Not now" }).click());
    await act(async () => answer(true));

    expect(input()).toBeInTheDocument();
  });

  it("has no accessibility violations before or after Open Settings", async () => {
    const { user, view, openSettings } = await setupPermission();
    expect(await accessibilityViolations(view.container)).toEqual([]);

    await user.click(openSettings());
    expect(await accessibilityViolations(view.container)).toEqual([]);
  });
});
