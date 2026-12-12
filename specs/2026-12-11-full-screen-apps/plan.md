# Plan: Show over full-screen apps

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-3b-full-screen-apps` and the working tree is clean.
2. Run `npm run check` to confirm the starting point is green.
3. In `src-tauri/Cargo.toml`, add a `[target.'cfg(target_os = "macos")'.dependencies]` section with `objc2 = "0.6"` and `objc2-app-kit = "0.3"` (with only the features needed, such as `NSPanel`, `NSWindow`, `NSResponder` and `NSGraphics`). Check that `Cargo.lock` gains no new packages.

## 2. Spike (strip only, about half a day)

1. In `panel.rs`, define `NextStepStripPanel`, an `NSPanel` subclass with `define_class!` whose `canBecomeKeyWindow` returns `true` and `canBecomeMainWindow` returns `false`.
2. In `setup`, after placing the strip, get its `ns_window()`, swap its class with `object_setClass`, add the `NonactivatingPanel` style mask bit, set collection behaviour `CanJoinAllSpaces | FullScreenAuxiliary`, set `hidesOnDeactivate` to `false`, and keep the floating level.
3. Run `npm run tauri dev`, put Safari in full screen, and switch to its Space. Check that the strip shows, takes typing, and that clicking it doesn't make Safari leave full screen.
4. If it doesn't show, try the status bar level. If it still doesn't show, stop and tell the user.
5. Fill in "Spike result" in `requirements.md`: what worked, the level, whether the Dock icon could stay, whether the phase 2 first-click issue changed, and anything surprising (for example tao behaviour lost with the class swap).

## 3. Panel settings

1. In `panel.rs`, add a `PanelSpec` struct (`can_become_key`, `level`, `joins_all_spaces`, `full_screen_auxiliary`, `ignores_cycle`) with a `PanelLevel` enum (`Floating`, `StatusBar`), and `panel_spec(label: &str) -> Option<PanelSpec>`: `Some` for `main` and `overlay`, `None` otherwise. This part compiles on every platform.
2. Use the level the spike settled on for both windows.

## 4. Native panels for both windows

1. Add `NextStepOverlayPanel`, whose `canBecomeKeyWindow` and `canBecomeMainWindow` both return `false`.
2. Add `make_panel(window: &WebviewWindow, spec: &PanelSpec) -> tauri::Result<()>` under `cfg(target_os = "macos")`: it swaps the class (strip or overlay subclass from `spec.can_become_key`), adds `NonactivatingPanel`, sets the collection behaviour and level from `spec`, and sets `hidesOnDeactivate` to `false`. On other platforms it does nothing. Keep all `unsafe` blocks in this function, each with a `// SAFETY:` comment.
3. In `lib.rs`, call `make_panel` with `panel_spec(OVERLAY)` in `place_and_show_overlay` after `set_ignore_cursor_events(true)` and before `show()`, and with `panel_spec(STRIP)` in `place_and_show_strip` before `show()`. Keep the overlay shown before the strip, and keep `set_focus()` for the strip.
4. Replace the spike code from section 2 with these calls.

## 5. Tests

1. Rust, `panel.rs`: `panel_spec("main")` can become key, joins all Spaces, is full-screen auxiliary, doesn't ignore cycle, and uses the chosen level.
2. Rust, `panel.rs`: `panel_spec("overlay")` can't become key, joins all Spaces, is full-screen auxiliary, ignores cycle, and uses the same level as the strip.
3. Rust, `panel.rs`: `panel_spec` returns `None` for an unknown label.
4. Keep the existing window config, capability, `closes_app`, `strip_position` and `overlay_rect` tests passing unchanged.

## 6. Housekeeping

1. Update the "Full-screen Spaces (phase 3b)" follow-up in `specs/2026-12-09-floating-strip/validation.md` to say it's fixed in phase 3b, and tick it once the manual checks pass.
2. Add a paragraph on phase 3b to "Relation to other specs" in `specs/design.md`, and add "including full-screen apps' Spaces" to the window row if it's still accurate.
3. Tick phase 3b in `specs/roadmap.md`.
4. Run `npm run format` and `npm run format:rust`, then `npm run check`.
5. Run the `changelog` skill before merging.
