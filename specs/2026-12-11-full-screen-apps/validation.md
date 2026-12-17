# Validation: Show over full-screen apps

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [x] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] The Rust `panel_spec` tests (strip, overlay, unknown label) are among the passing tests, and every earlier Rust and Vitest test still passes.
- [x] `cargo tree --manifest-path src-tauri/Cargo.toml -i objc2-app-kit` shows it as a direct dependency, and `git diff main -- src-tauri/Cargo.lock` adds no new packages.

## Sanity checks

- [x] Set the overlay's `can_become_key` to `true` in `panel_spec`: an overlay `panel_spec` test fails. Revert it.
- [x] Drop `full_screen_auxiliary` from the strip's spec: a strip `panel_spec` test fails. Run `npm run tauri dev` with it still dropped: the strip no longer shows on Safari's full-screen Space. Revert it.
- [x] Comment out the `NonactivatingPanel` style mask line and run `npm run tauri dev`: the strip no longer shows over full-screen Safari, or clicking it makes Safari leave its Space. Revert it.

## Manual checks

Run `npm run tauri dev` unless stated otherwise. For each full-screen check, the strip and the amber test outline must both be visible on the full-screen Space.

- [x] "Spike result" in `requirements.md` is filled in.
- [x] **Safari in full screen** (green button or ⌃⌘F): the strip and outline show. Clicking the strip's text box and typing puts the text in the strip, and Safari stays full screen.
- [x] **Finder or Notes in full screen:** the strip and outline show, and clicks inside and around the outline reach the app.
- [x] **A full-screen video** (QuickTime, or a video in Safari in full screen): the strip and outline show above the video.
- [x] **Split View** (two apps side by side in full screen): the strip and outline show, and clicks reach both apps.
- [x] On a full-screen Space, clicking into the full-screen app and typing puts the text there, not in the strip or the overlay.
- [x] Moving between a full-screen Space and the desktop with Ctrl+← and Ctrl+→ keeps both windows visible on each, without flicker that hides them.
- [x] On the ordinary desktop, everything from phase 3's manual checks still holds: the strip has focus at launch, clicks pass through the overlay, the strip is drawn above the overlay, and the outline follows Ctrl+→ to another Space.
- [x] The app still has a Dock icon and a ⌘-Tab entry. The overlay never appears in ⌘-Tab or in window cycling (⌘\`), and never takes focus.
- [x] Neither window hides when another app is active.
- [x] Menus from other apps draw above the strip and the outline. Dialogs may sit under them, so that the outline can point at things inside a dialog.
- [x] Clicking the wallpaper, which slides other windows aside, leaves the strip and the outline in place, and the strip's buttons still work.
- [x] Closing the strip with × or ⌘Q quits the app: `pgrep -x next-step` prints nothing.
- [x] `npm run tauri build` succeeds, and the built `Next Step.app` passes the Safari full-screen check above.

## Code review checklist

- [x] The AppKit code and the `objc2` dependencies are only under `cfg(target_os = "macos")`, and `panel_spec` compiles on every platform.
- [x] Every `unsafe` block is in `panel.rs` and has a `// SAFETY:` comment.
- [x] Both windows get `NonactivatingPanel`, `CanJoinAllSpaces | FullScreenAuxiliary | Stationary`, `hidesOnDeactivate = false` and the same level; the overlay also gets `IgnoresCycle`.
- [x] The strip's panel class can become key but not main; the overlay's can become neither.
- [x] The level is no higher than the status bar level, and matches "Spike result".
- [x] Panels are made after the windows are placed and before they're shown; the overlay is still shown first and the strip still gets `set_focus()`.
- [x] `restore_window` runs on `CloseRequested`, and the strip has `acceptFirstMouse` on, checked by the Rust config test.
- [x] The activation policy is unchanged, so the Dock icon stays.
- [x] No plugin or new crate was added.
- [x] No React, HTML or CSS file changed.
- [x] Phase 3b is ticked in `specs/roadmap.md`, `specs/design.md` describes it, and the phase 2 full-screen follow-up is marked fixed.
- [x] Nothing out of scope was added: no accessory mode, levels above the status bar, several screens, screen-change handling or UI changes.

## Findings

From the manual checks on 2026-12-15, run on the built app with TextEdit as the full-screen app.

- [x] **× crashed the app.** Changing the window's class hid the observers WebKit had registered on it, so closing the strip threw `NSRangeException`. Fixed with `restore_window`: × now exits with code 0 and no exception.
- [x] **Strip buttons stopped working.** Once another app had been active, Start, Cancel and × ignored every click. Fixed with `acceptFirstMouse`: each one now works on the first click, in full screen; Start and Cancel also checked on the desktop.
- [x] **Clicking the strip still activates Next Step (phase 5).** The non-activating style doesn't fully take effect when it's added after the window is created. The full-screen app keeps its Space, so this doesn't block merging, but phase 5 must not read Next Step's own window as the frontmost one. Handled in phase 5, which remembers the last active app that isn't Next Step.
- [x] **Dialogs draw under the strip.** Another app's dialog (window level 0) is below the strip and the outline (level 3) where they overlap. Accepted, because the outline has to draw over dialogs to point at their buttons. The check above now covers menus only.
- [x] **Clicking the wallpaper hid both windows.** macOS's "click wallpaper to reveal desktop" slid the strip and outline away with every other window. Fixed with the `Stationary` collection behaviour.
- [ ] **⌘-Tab leaves the full-screen Space (phase 13).** Switching to Next Step with ⌘-Tab, or launching it, moves the user from a full-screen app to the desktop.
