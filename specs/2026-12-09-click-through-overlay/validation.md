# Validation: Click-through overlay

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [ ] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [ ] The GitHub Actions CI workflow passes on the pull request.
- [ ] `npm run build` writes both `dist/index.html` and `dist/overlay.html`.
- [ ] The Vitest highlight and overlay tests are among the passing tests, and the strip tests still pass.
- [ ] The Rust tests for `overlay_rect` (1×, 2×, multi-monitor offset), both windows' config, the `default` capability and `closes_app` are among the passing tests.

## Sanity checks

- [ ] Change the 5 px gap in `Highlight` to 0: a highlight position test fails. Revert it.
- [ ] Remove `aria-hidden` from the overlay container: the overlay test fails. Revert it.
- [ ] Set the overlay's `focusable` to `true` in `tauri.conf.json`: the Rust config test fails. Revert it.
- [ ] Add `"overlay"` to the `default` capability's windows: the capability test fails. Revert it.
- [ ] Remove the `on_window_event` handler and run `npm run tauri dev`: after ×, the outline stays on screen and the app keeps running. Quit it with Ctrl+C, then revert.
- [ ] Comment out `set_ignore_cursor_events(true)` and run `npm run tauri dev`: clicks inside the screen no longer reach apps underneath. Revert it.

## Manual checks

Run `npm run tauri dev` unless stated otherwise.

- [ ] An amber outline with a pulsing glow appears near the top-left of the main screen, about 160 px from the left and 200 px from the top, clear of the strip. Nothing else of the overlay is visible: no frame, shadow, tint or background.
- [ ] With a Finder window under the outline, clicking inside and around the outline selects and opens files as usual. Scrolling and hovering work there too.
- [ ] Clicks anywhere else on screen, including the menu bar and desktop, reach what's underneath.
- [ ] The strip still has focus at launch: typing goes straight into its text box, and Start, Cancel and × work with the mouse.
- [ ] Clicking into another app (for example TextEdit) and typing puts the text there, not in the overlay. The outline and strip stay visible on top.
- [ ] The overlay never appears in ⌘-Tab or as a separate window in Mission Control's window list, and never takes focus.
- [ ] The strip is drawn above the overlay.
- [ ] Switching to another Space with Ctrl+→ keeps the outline visible, and clicks still pass through it there.
- [ ] With "Reduce motion" on (System Settings → Accessibility → Display), the outline has a steady glow and doesn't pulse.
- [ ] Closing the strip with × removes the outline too and quits the app: `pgrep -x next-step` prints nothing. The same is true for ⌘Q.
- [ ] `npm run tauri build` succeeds, and the built `Next Step.app` behaves the same.

## Code review checklist

- [ ] The overlay's window config matches `requirements.md`: label `overlay`, `overlay.html`, frameless, transparent, no shadow, always on top, on all workspaces, not resizable, not focusable, not focused, hidden at start.
- [ ] `set_ignore_cursor_events(true)` is called before the overlay is shown, and the overlay is never given focus.
- [ ] The overlay is shown before the strip, and stays hidden if there's no monitor.
- [ ] The app exits when `main` is destroyed, and not when `overlay` is.
- [ ] `overlay_rect` is pure, and the strip's placement finds its config by label.
- [ ] The overlay has no capability, and `default` names only `main`.
- [ ] `TEST_TARGET` is defined once, and `Highlight` takes the frame as a prop.
- [ ] The highlight's colours, sizes and timing match "On-screen highlight" in `specs/design.md`, with tokens in `src/styles.css`.
- [ ] The overlay page imports nothing from `src/strip/`.
- [ ] Phase 3 is ticked in `specs/roadmap.md`, and `specs/design.md` describes what phase 3 built.
- [ ] Phase 3b (full-screen apps) is in `specs/roadmap.md`, not ticked.
- [ ] Nothing out of scope was added: no native panels, full-screen Space support, accessibility-tree reading, Pause, Show me, messages between the windows, several screens, Dock-level drawing or screen-change handling.
