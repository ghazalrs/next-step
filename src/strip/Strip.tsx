import { useCallback, useRef, useState } from "react";
import { AskState } from "./AskState";
import { accessibilityGranted } from "./permission";
import { PermissionState } from "./PermissionState";
import { WorkingState } from "./WorkingState";

type StripState =
  { name: "ask" } | { name: "permission" | "working"; goal: string };

/**
 * The floating strip at the top centre of the screen (see specs/design.md).
 *
 * Three of its states exist so far: Ask, Permission (only when macOS hasn't given Next
 * Step the Accessibility permission), and a placeholder "Working out the steps", which
 * phase 7 connects to the model.
 */
export function Strip() {
  const [state, setState] = useState<StripState>({ name: "ask" });
  const starting = useRef(false);

  // Checked on every Start, because the user can turn the permission off at any time.
  async function handleStart(goal: string) {
    if (starting.current) return;
    starting.current = true;
    const granted = await accessibilityGranted();
    starting.current = false;
    setState({ name: granted ? "working" : "permission", goal });
  }

  const handleGranted = useCallback(() => {
    setState((current) =>
      current.name === "permission" ? { ...current, name: "working" } : current,
    );
  }, []);

  const backToAsk = () => setState({ name: "ask" });

  return (
    <section
      aria-label="Next Step"
      className="flex h-full items-center gap-3 rounded-strip border border-strip-border bg-strip ps-5 pe-2 text-start text-sentence font-medium text-shadow-strip"
    >
      {state.name === "ask" && (
        <AskState onStart={(goal) => void handleStart(goal)} />
      )}
      {state.name === "permission" && (
        <PermissionState onGranted={handleGranted} onNotNow={backToAsk} />
      )}
      {state.name === "working" && (
        <WorkingState goal={state.goal} onCancel={backToAsk} />
      )}
    </section>
  );
}
