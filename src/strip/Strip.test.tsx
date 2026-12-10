import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { Strip } from "./Strip";
import { closeWindow } from "./window";

vi.mock("./window", () => ({
  closeWindow: vi.fn(() => Promise.resolve()),
}));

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
