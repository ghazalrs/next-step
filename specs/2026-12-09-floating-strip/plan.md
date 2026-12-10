# Plan: Floating strip

See `requirements.md` for scope and decisions, `validation.md` for the criteria to merge, and `specs/design.md` for the strip's look and wording.

## 1. Prepare

1. Confirm the current branch is `phase-2-floating-panel`.
2. Run `npm run check` to confirm the starting point is green.

## 2. Tailwind setup

1. Install `tailwindcss` and `@tailwindcss/vite` as dev dependencies, and add the plugin to `vite.config.ts`.
2. Create `src/styles.css` with `@import "tailwindcss";` and the strip's tokens from the "Look" table in `specs/design.md`: strip tint and border, text, muted text, placeholder, target, primary and secondary buttons, focus ring, and the three dot colours. Add the 16 px sentence size, the 15 px button size, the 40 px button size, the 26 px strip radius and the text shadow. Under `prefers-contrast: more`, raise the tint to 85% and the border to 40% white.
3. Import `styles.css` in `src/main.tsx`.
4. Make `html`, `body` and `#root` transparent so the desktop shows through the strip's tint.

## 3. Window config

1. In `src-tauri/tauri.conf.json`, give the window `"label": "main"`, width 630, height 60, `"resizable": false`, `"decorations": false`, `"transparent": true`, `"shadow": false`, `"alwaysOnTop": true`, `"visibleOnAllWorkspaces": true` and `"visible": false` (shown after it's placed). No `windowEffects`.
2. Set `"app": { "macOSPrivateApi": true }`, and add the `macos-private-api` feature to `tauri` in `src-tauri/Cargo.toml`.
3. In `src-tauri/capabilities/default.json`, add `core:window:allow-close`.

## 4. Placement

1. Add `src-tauri/src/strip.rs` with a pure function, `strip_position(work_area, scale_factor, strip_size) -> PhysicalPosition<i32>`. It returns the top-left corner that centres the strip horizontally in the usable area, 12 logical pixels below its top. If the strip is wider than the usable area, it's clamped to the left.
2. In `lib.rs`, add a `setup` hook that gets the `main` window and the primary monitor, calls `strip_position`, sets the position, then shows and focuses the window. If there's no monitor, it shows the window where Tauri put it.

## 5. Strip UI

1. Split the UI into `src/strip/Strip.tsx` (owns the goal state and draws the pill), `src/strip/AskState.tsx`, `src/strip/WorkingState.tsx` and `src/strip/buttons.ts` (the shared primary, secondary and icon button styles). `App.tsx` renders `<Strip />`.
2. **Strip:** a `<section aria-label="Next Step">` drawn as the pill, with 20 px padding at the start and 8 px at the end, content centred vertically, and 12 px between items.
3. **AskState:** a `<form>` with a visually hidden `<label>` "What would you like to do?" tied to a text input with the same placeholder (`maxLength={200}`, `autoFocus`), a primary "Start" button, disabled while the trimmed value is empty, and an icon button (`aria-label="Close Next Step"`, visible ×) that calls `closeWindow()`. The window call sits in `src/strip/window.ts`, so tests can mock it.
4. **WorkingState:** the working dots (6 px, brightening in turn in a 1.2 s wave; still at 100%, 60% and 30% white with `motion-reduce`), a `<p role="status">` "Working out the steps for "_goal_"" with the trimmed goal, cut off with an ellipsis if too long, then a secondary "Cancel" button with focus. Cancel clears the goal, which brings back an empty, focused Ask state.
5. Style everything with Tailwind using the theme tokens. Use logical utilities (`ps-`/`pe-`, `ms-`/`me-`, `text-start`) instead of left and right ones. Use amber `focus-visible` rings on every button. The text box has none: its blinking cursor shows the focus, and a ring there would show all the time while typing.

## 6. Tests

1. Install `axe-core` as a dev dependency.
2. Replace `src/App.test.tsx` with `src/strip/Strip.test.tsx`, covering:
   - the region "Next Step", the labelled and focused text box with its placeholder, Start and Close render
   - Start is disabled for empty and space-only input, and Enter then does nothing
   - typing a goal and pressing Enter shows "Working out the steps" with the trimmed goal, and Cancel has focus
   - clicking Start does the same
   - Close only shows in the Ask state
   - Cancel returns to an empty, focused text box
   - the close button calls `closeWindow()` (mocked)
   - axe reports no violations, in both the Ask and the "Working out the steps" states
3. Rust: test `strip_position` for a 1× screen, a 2× (Retina) screen, a usable area below the menu bar, a usable area narrower than the strip, and a screen offset in a multi-monitor layout.
4. Rust: update the config test to assert the `main` window is 630×60, not resizable, frameless, transparent, without a shadow, always on top and visible on all workspaces, and that `macos_private_api` is on.

## 7. Housekeeping

1. Update `specs/tech-stack.md`: add Tailwind CSS v4 to the desktop app table, and `axe-core` to tooling.
2. Update the README wording from "panel at the side of the screen" to the strip.
3. Rename and tick phase 2 in `specs/roadmap.md`, and change "panel" to "strip" in later items.
4. Update the "Relation to other specs" section of `specs/design.md`.
5. Run `npm run format`, then `npm run check`.
6. Run the `changelog` skill before merging.
