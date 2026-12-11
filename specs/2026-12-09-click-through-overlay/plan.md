# Plan: Click-through overlay

See `requirements.md` for scope and decisions, `validation.md` for the criteria to merge, and "On-screen highlight" in `specs/design.md` for the outline's look.

## 1. Prepare

1. Confirm the current branch is `phase-3-click-through-overlay` and the working tree is clean.
2. Run `npm run check` to confirm the starting point is green.

## 2. Overlay page

1. Add `overlay.html` at the project root, like `index.html` (title "Next Step overlay"), loading `/src/overlay/main.tsx`.
2. In `vite.config.ts`, set `build.rolldownOptions.input` to `{ main: "index.html", overlay: "overlay.html" }`, using absolute paths from `import.meta.dirname`.
3. Add `src/overlay/main.tsx`, which imports `../styles.css` and renders `<Overlay />` in `React.StrictMode`.
4. Make sure `html`, `body` and `#root` are transparent and `overflow: hidden` for the overlay page, and that this doesn't change the strip.

## 3. Highlight

1. Add the highlight tokens to `src/styles.css`: the `#d97706` outline colour and the glow colours, and a `highlight-pulse` keyframe (`0 0 0 3px rgb(217 119 6 / 0.35)` to `0 0 0 10px rgb(217 119 6 / 0.08)`, 1.8 s, infinite).
2. Add `src/overlay/testTarget.ts` exporting `TEST_TARGET = { x: 160, y: 200, width: 240, height: 44 }` and a `Frame` type (`x`, `y`, `width`, `height`, logical pixels).
3. Add `src/overlay/Highlight.tsx`: an absolutely positioned box at `x - 5`, `y - 5`, sized `width + 10` × `height + 10`, with a 2 px outline, 12 px radius and the pulse. Under `motion-reduce`, no animation and a steady `0 0 0 6px` glow.
4. Add `src/overlay/Overlay.tsx`: a full-size, `aria-hidden="true"`, `pointer-events-none` container with `<Highlight frame={TEST_TARGET} />`.

## 4. Window config

1. In `src-tauri/tauri.conf.json`, add a second window: `"label": "overlay"`, `"url": "overlay.html"`, `"title": "Next Step overlay"`, `"decorations": false`, `"transparent": true`, `"shadow": false`, `"alwaysOnTop": true`, `"visibleOnAllWorkspaces": true`, `"resizable": false`, `"focus": false`, `"focusable": false`, `"visible": false`.
2. In `src-tauri/capabilities/default.json`, keep `"windows": ["main"]` and update its description to say it's the strip's capability. Add none for the overlay.

## 5. Placement and click-through

1. Add `src-tauri/src/overlay.rs` with a pure `overlay_rect(position: PhysicalPosition<i32>, size: PhysicalSize<u32>) -> PhysicalRect<i32, u32>` that returns the monitor's whole area.
2. In `lib.rs`, change `place_and_show_strip` to find its config by the `main` label rather than `windows.first()`.
3. Add `place_and_show_overlay(app)`: get the `overlay` window and the primary monitor; if there's no monitor, leave it hidden. Otherwise set its position and size from `overlay_rect`, call `set_ignore_cursor_events(true)`, then `show()` without `set_focus()`.
4. In `setup`, call `place_and_show_overlay` before `place_and_show_strip`.
5. Add a pure `closes_app(label: &str, event: &WindowEvent) -> bool`, true only for `WindowEvent::Destroyed` on `main`. In `run`, add `.on_window_event(...)` that calls `window.app_handle().exit(0)` when it returns true, so closing the strip doesn't leave the overlay running on its own.

## 6. Tests

1. Vitest, `src/overlay/Highlight.test.tsx`:
   - for `TEST_TARGET`, the box's `left`, `top`, `width` and `height` are 155, 195, 250 and 54 px
   - for another frame, the box moves and resizes to match (5 px outside)
   - it has the pulse animation class and the `motion-reduce` steady-glow classes
   - `Overlay` renders the highlight inside an `aria-hidden` container that ignores pointer events
2. Rust, `overlay.rs`: `overlay_rect` for a 1× screen, a 2× Retina screen and a screen offset in a multi-monitor layout.
3. Rust, `lib.rs` config test: there are two windows. Look up `main` by label for the existing strip asserts. For `overlay`, assert the URL is `overlay.html`, and that it's frameless, transparent, shadowless, always on top, on all workspaces, not resizable, not focusable, not focused at start, and hidden at start.
4. Rust: a test that the `default` capability names only the `main` window (parse `capabilities/default.json` with `serde_json`).
5. Rust, `lib.rs`: `closes_app` is true for `Destroyed` on `main`, and false for `Destroyed` on `overlay` and for another event on `main` (such as `Focused(false)`).

## 7. Housekeeping

1. Update "Relation to other specs" in `specs/design.md` to describe what phase 3 builds.
2. Note the overlay window in `specs/tech-stack.md` if it lists the app's windows.
3. Tick phase 3 in `specs/roadmap.md`.
4. Run `npm run format`, then `npm run check`.
5. Run the `changelog` skill before merging.
