/** Shared button styles from specs/design.md: 40 px tall, fully rounded, amber focus ring. */

const base =
  "h-button shrink-0 rounded-full text-button font-semibold text-shadow-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:cursor-not-allowed disabled:opacity-50";

/** The one action to take next. */
export const primaryButton = `${base} bg-primary px-5 text-on-primary`;

/** Cancel, Not now, Stop and similar. */
export const secondaryButton = `${base} bg-secondary px-5 text-text hover:bg-secondary-hover`;

/** A 40 px circle holding an icon; needs an aria-label. */
export const iconButton = `${base} flex w-button items-center justify-center bg-secondary text-text hover:bg-secondary-hover`;
