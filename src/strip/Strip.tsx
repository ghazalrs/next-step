import { useState } from "react";
import { AskState } from "./AskState";
import { WorkingState } from "./WorkingState";

/**
 * The floating strip at the top centre of the screen (see specs/design.md).
 *
 * Phase 2 builds two of its states: Ask, and a placeholder "Working out the steps"
 * state shown after Start, which phase 7 connects to the model.
 */
export function Strip() {
  const [goal, setGoal] = useState<string | null>(null);

  return (
    <section
      aria-label="Next Step"
      className="flex h-full items-center gap-3 rounded-strip border border-strip-border bg-strip ps-5 pe-2 text-start text-sentence font-medium text-shadow-strip"
    >
      {goal === null ? (
        <AskState onStart={setGoal} />
      ) : (
        <WorkingState goal={goal} onCancel={() => setGoal(null)} />
      )}
    </section>
  );
}
