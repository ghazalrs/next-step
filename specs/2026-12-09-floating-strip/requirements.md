# Requirements: Floating strip

Branch: `phase-2-floating-panel`
Roadmap item: **2. Floating strip.** A small, see-through, always-on-top strip at the top centre of the screen, with a text box for the user's goal. It has no behaviour yet.

## Context

Phase 1 left a Tauri 2.13 + React 19 app with one default window (label `main`, 800×600, native title bar) showing a placeholder "Next Step" heading. There is no styling yet. `npm run check` runs every check, and CI runs it on macOS.

This phase was first written for a tall 360×520 side panel. On 2026-12-09 the design changed to the **floating strip** described in `specs/design.md`: one see-through, pill-shaped strip at the top centre of the screen that shows one sentence at a time. This spec now builds the strip. `specs/design.md` is the source for its look, wording and states; where the two disagree, update one so they match.

The mission shapes it: it is for **any non-technical user**. So the wording is plain, the controls are clearly labelled, and the strip stays small and always in the same place, so it never hides what the user is looking for and they always know where to look.

Later phases build on it. Phase 3 adds the overlay window that outlines the target in amber, phase 4 adds the Permission state, phase 6 adds the watching dot and Pause, and phases 7–8 add the real "Working out the steps" request and the Step states. Phases 25–26 bring in translations and right-to-left layout, so the styles use logical (start/end) properties from the beginning.

## In scope

- **Window:** frameless, transparent with no window shadow, always on top, not resizable, 630×60 logical pixels, and visible on every Space. The app still shows in the Dock and in ⌘-Tab.
- **Placement:** on launch, the strip is horizontally centred on the main screen, 12 px below the menu bar (the top of the usable area). It's calculated in Rust from `Monitor::work_area()` and the scale factor. It can't be dragged.
- **Look:** a fully rounded pill (26 px radius) with a `rgb(10 10 12 / 0.55)` tint and no blur, so the desktop shows through, and a 1 px `rgb(255 255 255 / 0.18)` border. White 16 px text with a soft shadow. The tokens and sizes are those in the "Look" table of `specs/design.md`. It looks the same in light and dark mode.
- **Ask state (design state 1):** a text box whose placeholder is "What would you like to do?", a white "Start" button, and a round × button labelled "Close Next Step" that quits the app. The text box has focus at launch, and Enter submits. The box also has a visually hidden `<label>` with the same question, so VoiceOver keeps its name once the user types.
- **Empty input:** Start is disabled while the text box is empty or only spaces, and Enter does nothing.
- **Working out the steps (design state 3), as a placeholder:** after Start, the strip shows "Working out the steps for "_goal_"" with the trimmed goal, after three working dots that brighten in turn (still with "Reduce motion" on), and a Cancel button with focus. Nothing is requested yet; it waits until Cancel. Cancel returns to an empty Ask state with focus in the text box. Phase 7 makes the request.
- **Accessibility:** the strip is a region labelled "Next Step". The "Working out the steps" sentence has `role="status"`, so VoiceOver reads it. Every button has a visible amber focus ring. The text box shows focus with its cursor instead, since a ring would stay on the whole time the user types. With macOS "Increase contrast" on, the tint rises to 85% and the border to 40% white.
- **Tests:** Vitest tests for both states and an automated axe check of each. A Rust unit test checks the window config, and another checks the placement calculation.
- **Permissions:** the `main` window capability adds `core:window:allow-close`, and nothing else.

## Out of scope

- The overlay window and the amber outline (phase 3).
- The Permission state and permission checks (phase 4).
- Accessibility-tree reading and any capture (phases 4–5).
- The watching dot, Pause and the Paused state (phase 6).
- Requesting the plan, and the Step, Step worked, Wrong turn, Nudge and All done states (phases 7 onwards).
- Sizing the window to its content (up to 820 px, wrapping to a second line). The Ask state has a fixed width, so this comes with the Step states, whose sentences vary in length. Until then, a long goal is cut off with an ellipsis in "Working out the steps".
- Dragging the strip or remembering a position.
- Hiding the app from the Dock and ⌘-Tab, a global show/hide shortcut, and a menu bar icon.
- Showing above full-screen apps. That needs a native `NSPanel`, so it will come later if testers need it.
- The open questions in `specs/design.md` (Close in every state, notch screens, several screens).
- Translations, Persian and RTL (phases 25–26), although logical properties are used now.
- Spoken goals and read-aloud (phases 23–24).

## Decisions

| Decision            | Choice                                                                              | Reason                                                                                                                                |
| ------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Shape               | The floating strip from `specs/design.md`, not the earlier 360×520 side panel       | Chosen on 2026-12-09. It's small, so it never hides what the user is looking for, and always in the same place.                       |
| Styling             | Tailwind CSS v4 (`@tailwindcss/vite`) with the design's tokens in `src/styles.css`  | The user's preference. Its fixed scales keep sizes consistent, and it supports RTL (`ms-`/`me-`, `rtl:`) when needed.                 |
| Window look         | Frameless, transparent, no shadow, no vibrancy blur; the pill is drawn in CSS       | The design wants the desktop to show through. A blur looked too solid. Needs `macOSPrivateApi`, which only matters for the App Store. |
| Size and placement  | 630×60, fixed, centred 12 px below the menu bar on the main screen                  | The Ask state's size in the prototype. The window is only as big as the strip, so it doesn't block clicks around it.                  |
| Placement code      | A pure Rust function of usable area, scale factor and strip size, called in `setup` | It can be unit-tested without a real screen, and it handles Retina scaling in one place.                                              |
| Moving              | Not draggable                                                                       | The design keeps it where users expect it.                                                                                            |
| Quitting            | A labelled × button in the Ask state that quits the app, plus ⌘Q                    | With no title bar, users need an obvious way out. Whether other states need one is an open question in the design.                    |
| After Start         | The design's "Working out the steps" state, waiting until Cancel                    | Gives visible feedback now in the design's own words, and phase 7 replaces the wait with a real request.                              |
| Empty input         | Start is disabled until there's non-space text                                      | Prevents an empty goal without an error message.                                                                                      |
| Goal length         | At most 200 characters (`maxLength`)                                                | Goals are short sentences. This keeps the layout and later prompts bounded.                                                           |
| Light and dark mode | The same dark tint and white text in both                                           | The strip sits over other apps, not inside one, so it should read the same over any desktop.                                          |
| Accessibility check | `axe-core` run in Vitest, plus manual keyboard and VoiceOver checks                 | Catches missing labels and roles automatically. Keyboard and screen-reader behaviour, and contrast over real windows, need a person.  |
