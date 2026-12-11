import type { Frame } from "./testTarget";

/** Space between the target's frame and the outer edge of the outline, in logical pixels. */
const GAP = 5;

type HighlightProps = {
  frame: Frame;
};

/**
 * The amber outline around the thing to click (see "On-screen highlight" in
 * specs/design.md). Its glow pulses, or stays steady with "Reduce motion" on.
 */
export function Highlight({ frame }: HighlightProps) {
  return (
    <div
      data-testid="highlight"
      className="absolute box-border animate-highlight-pulse rounded-highlight border-2 border-highlight motion-reduce:animate-none motion-reduce:shadow-highlight-steady"
      style={{
        left: frame.x - GAP,
        top: frame.y - GAP,
        width: frame.width + GAP * 2,
        height: frame.height + GAP * 2,
      }}
    />
  );
}
