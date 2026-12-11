import { Highlight } from "./Highlight";
import { TEST_TARGET } from "./testTarget";

/**
 * The full-screen, click-through layer that shows where to click. It is only a visual
 * pointer, so it is hidden from VoiceOver: the strip's sentence names the target.
 */
export function Overlay() {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none relative h-full w-full"
    >
      <Highlight frame={TEST_TARGET} />
    </div>
  );
}
