import { useId, useState, type FormEvent } from "react";
import { iconButton, primaryButton } from "./buttons";
import { closeWindow } from "./window";

export const GOAL_MAX_LENGTH = 200;
export const ASK_QUESTION = "What would you like to do?";

type AskStateProps = {
  onStart: (goal: string) => void;
};

/**
 * State 1, Ask: a text box with the question as its placeholder, Start, and Close.
 * Start stays disabled until there is real text.
 */
export function AskState({ onStart }: AskStateProps) {
  const inputId = useId();
  const [value, setValue] = useState("");
  const goal = value.trim();

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (goal) onStart(goal);
  }

  return (
    <form
      onSubmit={handleSubmit}
      className="flex min-w-0 flex-1 items-center gap-3"
    >
      {/* The placeholder shows the question; the label gives it a lasting name for VoiceOver. */}
      <label htmlFor={inputId} className="sr-only">
        {ASK_QUESTION}
      </label>
      <input
        id={inputId}
        type="text"
        value={value}
        onChange={(event) => setValue(event.target.value)}
        maxLength={GOAL_MAX_LENGTH}
        placeholder={ASK_QUESTION}
        autoComplete="off"
        spellCheck={false}
        autoFocus
        className="h-button min-w-0 flex-1 rounded-full bg-transparent px-2 -ms-2 text-text placeholder:text-placeholder outline-none"
      />
      <button type="submit" disabled={!goal} className={primaryButton}>
        Start
      </button>
      <button
        type="button"
        aria-label="Close Next Step"
        onClick={() => void closeWindow()}
        className={iconButton}
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 16 16"
          className="size-3.5"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.75"
          strokeLinecap="round"
        >
          <path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
        </svg>
      </button>
    </form>
  );
}
