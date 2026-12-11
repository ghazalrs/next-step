# Requirements: Click-through overlay

Branch: `phase-3-click-through-overlay`
Roadmap item: **3. Click-through overlay.** A full-screen, transparent, click-through window that draws a test highlight at fixed coordinates, without blocking clicks underneath.

## Context

Phase 2 left one window, the floating strip (label `main`, 630×60, frameless, transparent, always on top, visible on all Spaces). It's placed by `strip::strip_position` in a `setup` hook in `src-tauri/src/lib.rs`. Its page is `index.html`, which renders `<Strip />` from `src/strip/`. Styling uses Tailwind CSS v4 with the design's tokens in `src/styles.css`. `npm run check` runs every check, and CI runs it on macOS.

The strip says what to do; the overlay shows where. In `specs/design.md`, "On-screen highlight" describes the amber outline that the overlay draws around the target element's frame. This phase builds the window that will draw it, and proves that a transparent window can sit above every app and draw on screen without getting in the user's way: clicks and typing must still reach the apps underneath and the strip.

Nothing decides where the outline goes yet. It's drawn around one test rectangle at fixed coordinates. Later phases build on this window: phase 5 reads element frames from the accessibility tree, phase 6 hides the outline while paused, and phase 9 maps the real target's frame to overlay coordinates (with scaling and several screens) and removes the test rectangle.

Tauri 2.13 gives what's needed: `focusable`, `transparent`, `alwaysOnTop` and `visibleOnAllWorkspaces` in the window config, `WebviewWindow::set_ignore_cursor_events(true)` for click-through, and `Monitor::position()`/`size()` for the full screen. Vite 8 builds several pages from `build.rolldownOptions.input`.

## In scope

- **Overlay window:** a second window, label `overlay`, declared in `tauri.conf.json` and loading `overlay.html`. Frameless, transparent with no shadow, always on top, visible on every Space, not resizable, not focusable, and hidden until it's placed.
- **Full screen:** in `setup`, the overlay is moved and sized to cover the whole main screen, menu bar and Dock area included (`Monitor::position()` and `Monitor::size()`, not the work area). If there's no monitor, the overlay stays hidden.
- **Click-through:** after placing it, `setup` calls `set_ignore_cursor_events(true)` on the overlay, then shows it without focusing it. Clicks, scrolling and hovering all reach whatever is underneath.
- **Order:** the overlay is shown before the strip, so the strip sits above it and keeps focus at launch.
- **Quitting:** closing the strip quits the whole app. Until now the strip was the only window, so closing it was enough. With the overlay still open, the app would keep running with no visible way to quit, so Rust now exits the app when the `main` window is destroyed.
- **Page:** a second Vite entry, `overlay.html`, rendering `<Overlay />` from `src/overlay/`. It shares `src/styles.css` (adding the highlight tokens there), and loads no strip code. `html`, `body` and `#root` are transparent, and the page can't scroll.
- **Test highlight:** one fixed rectangle, `TEST_TARGET = { x: 160, y: 200, width: 240, height: 44 }` in logical pixels from the top-left of the main screen, defined once in `src/overlay/testTarget.ts`. It sits below and to the left of the strip, so it never overlaps it. It's always drawn in this phase, in dev and built apps alike.
- **Highlight look**, from `specs/design.md`: a 2 px `#d97706` outline, 5 px outside the target's frame, 12 px corner radius, and a glow that pulses every 1.8 s from `0 0 0 3px` to `0 0 0 10px` of `rgb(217 119 6 / 0.35)` fading to `0.08`. With macOS "Reduce motion" on, no pulse: a steady 6 px glow. A `Highlight` component takes the target frame as a prop, so phase 9 can pass the real one.
- **Accessibility:** the overlay is decorative and never focused, so its content is `aria-hidden="true"` and VoiceOver has nothing to read.
- **Permissions:** the existing `default` capability is limited to the `main` window. The overlay gets no capability, since its page calls no Tauri APIs.
- **Tests:** Vitest tests for the highlight's position, size, pulse and Reduce-motion styles. Rust tests for the overlay's window config and for a pure function that turns a monitor into the overlay's position and size, and for the rule that only closing the strip quits the app.

## Out of scope

- Reading the accessibility tree or any real target (phases 4–5).
- Hiding the outline while paused, and the watching dot (phase 6).
- Mapping real element frames, display scaling of those frames, and several screens (phase 9). The overlay covers the main screen only.
- Moving the outline, or showing and hiding it from the strip. There's no communication between the two windows yet.
- The fast "Show me" pulse (with the Step states).
- Showing the strip or the overlay over full-screen apps (phase 3b, for both windows).
- Drawing above the Dock or the menu bar's own level. `alwaysOnTop` uses the floating window level, which is below the Dock. Raising the level needs native window code, so it comes later if testers need it.
- Reacting to screen changes after launch (resolution, plugging in a screen, moving the Dock).
- Removing the test rectangle (phase 9).

## Decisions

| Decision          | Choice                                                                                            | Reason                                                                                                           |
| ----------------- | ------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Page              | A separate `overlay.html` Vite entry with `src/overlay/`                                          | The overlay loads only its own code, and its permissions are kept apart from the strip's. Chosen by the user.    |
| Window definition | Declared in `tauri.conf.json`, sized and placed in `setup`                                        | Matches the strip, so a Rust test can check its config. The size depends on the screen, so it's set at launch.   |
| Coverage          | The whole main screen (`Monitor::position()` and `size()`), not the work area                     | Targets can be in the menu bar or near the Dock, so the overlay must be able to draw there.                      |
| Click-through     | `set_ignore_cursor_events(true)` from Rust, before the window is shown                            | Tauri's built-in way. Setting it before showing means there's never a moment when the overlay blocks clicks.     |
| Focus             | `focusable: false`, `focus: false`, shown before the strip                                        | Typing must stay with the user's app and the strip. The strip stays above the overlay and keeps focus at launch. |
| Quitting          | Exit the app from Rust when the `main` window is destroyed                                        | Covers × and any other way the strip closes, and keeps the strip's page and permissions unchanged.               |
| Full-screen apps  | Left to a new phase 3b, which handles the strip and the overlay together                          | It probably needs native panels, which are unproven here. Keeps this phase small. Chosen by the user.            |
| Test highlight    | Always drawn at `{ x: 160, y: 200, width: 240, height: 44 }`, until phase 9                       | Simplest, and the built app can be checked the same way as dev. Clear of the strip. Chosen by the user.          |
| Highlight look    | Outline, 1.8 s pulse and the Reduce-motion steady glow; no "Show me" yet                          | The look phase 9 needs, without building a feature nothing uses yet. Chosen by the user.                         |
| Coordinates       | Logical (CSS) pixels from the top-left of the overlay, which is the top-left of the main screen   | The webview already works in logical pixels. Converting the accessibility tree's screen points is phase 9's job. |
| Placement code    | A pure Rust function `overlay_rect(monitor_position, monitor_size)` in `src-tauri/src/overlay.rs` | Testable without a real screen, like `strip_position`.                                                           |
| Permissions       | No capability for the overlay; `default` names only `main`                                        | The overlay page calls no Tauri APIs, so it gets none (least privilege).                                         |
| Screen reader     | Overlay content is `aria-hidden`                                                                  | The outline is a visual pointer. The strip's sentence already names the target for VoiceOver users.              |
