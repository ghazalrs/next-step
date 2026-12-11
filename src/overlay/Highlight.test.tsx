import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Highlight } from "./Highlight";
import { Overlay } from "./Overlay";
import { TEST_TARGET } from "./testTarget";

describe("Highlight", () => {
  it("sits 5 px outside the test target on every side", () => {
    render(<Highlight frame={TEST_TARGET} />);

    expect(screen.getByTestId("highlight")).toHaveStyle({
      left: "155px",
      top: "195px",
      width: "250px",
      height: "54px",
    });
  });

  it("follows another frame's position and size", () => {
    render(<Highlight frame={{ x: 20, y: 30, width: 100, height: 50 }} />);

    expect(screen.getByTestId("highlight")).toHaveStyle({
      left: "15px",
      top: "25px",
      width: "110px",
      height: "60px",
    });
  });

  it("pulses, or has a steady glow with Reduce motion on", () => {
    render(<Highlight frame={TEST_TARGET} />);

    expect(screen.getByTestId("highlight")).toHaveClass(
      "animate-highlight-pulse",
      "motion-reduce:animate-none",
      "motion-reduce:shadow-highlight-steady",
    );
  });
});

describe("Overlay", () => {
  it("shows the highlight in a layer hidden from VoiceOver that ignores the pointer", () => {
    const { container } = render(<Overlay />);
    const layer = container.firstElementChild;

    expect(layer).toHaveAttribute("aria-hidden", "true");
    expect(layer).toHaveClass("pointer-events-none");
    expect(layer).toContainElement(screen.getByTestId("highlight"));
  });
});
