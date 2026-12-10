import { secondaryButton } from "./buttons";

type WorkingStateProps = {
  goal: string;
  onCancel: () => void;
};

/**
 * State 3, Working out the steps. In phase 2 it is a placeholder that waits until
 * Cancel; phase 7 replaces the wait with a real request for the plan.
 */
export function WorkingState({ goal, onCancel }: WorkingStateProps) {
  return (
    <>
      {/*
       * Leading mark: three dots that brighten in turn. With "Reduce motion" on they
       * stay still, fading from white to 60% and 30%, as in specs/design.md.
       */}
      <span aria-hidden="true" className="flex shrink-0 gap-1">
        <span className="size-1.5 rounded-full bg-text motion-safe:animate-working-dot" />
        <span className="size-1.5 rounded-full bg-text opacity-60 motion-safe:animate-working-dot motion-safe:[animation-delay:200ms]" />
        <span className="size-1.5 rounded-full bg-text opacity-30 motion-safe:animate-working-dot motion-safe:[animation-delay:400ms]" />
      </span>
      <p role="status" className="min-w-0 flex-1 truncate">
        Working out the steps for “{goal}”
      </p>
      <button
        type="button"
        onClick={onCancel}
        autoFocus
        className={secondaryButton}
      >
        Cancel
      </button>
    </>
  );
}
