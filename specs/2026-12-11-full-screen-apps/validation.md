# Validation: Show over full-screen apps

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] The Rust `panel_spec` tests (strip, overlay, unknown label) are among the passing tests, and every earlier Rust and Vitest test still passes.
- [x] `cargo tree --manifest-path src-tauri/Cargo.toml -i objc2-app-kit` shows it as a direct dependency, and `git diff main -- src-tauri/Cargo.lock` adds no new packages.

## Sanity checks

- [x] Set the overlay's `can_become_key` to `true` in `panel_spec`: an overlay `panel_spec` test fails. Revert it.
- [ ] Drop `full_screen_auxiliary` from the strip's spec: a strip `panel_spec` test fails. Run `npm run tauri dev` with it still dropped: the strip no longer shows on Safari's full-screen Space. Revert it.
- [ ] Comment out the `NonactivatingPanel` style mask line and run `npm run tauri dev`: the strip no longer shows over full-screen Safari, or clicking it makes Safari leave its Space. Revert it.

## Manual checks

Run `npm run tauri dev` unless stated otherwise. For each full-screen check, the strip and the amber test outline must both be visible on the full-screen Space.

- [x] "Spike result" in `requirements.md` is filled in.
- [ ] **Safari in full screen** (green button or ⌃⌘F): the strip and outline show. Clicking the strip's text box and typing puts the text in the strip, and Safari stays full screen.
- [ ] **Finder or Notes in full screen:** the strip and outline show, and clicks inside and around the outline reach the app.
- [ ] **A full-screen video** (QuickTime, or a video in Safari in full screen): the strip and outline show above the video.
- [ ] **Split View** (two apps side by side in full screen): the strip and outline show, and clicks reach both apps.
- [ ] On a full-screen Space, clicking into the full-screen app and typing puts the text there, not in the strip or the overlay.
- [ ] Moving between a full-screen Space and the desktop with Ctrl+← and Ctrl+→ keeps both windows visible on each, without flicker that hides them.
- [ ] On the ordinary desktop, everything from phase 3's manual checks still holds: the strip has focus at launch, clicks pass through the overlay, the strip is drawn above the overlay, and the outline follows Ctrl+→ to another Space.
- [ ] The app still has a Dock icon and a ⌘-Tab entry. The overlay never appears in ⌘-Tab or in window cycling (⌘\`), and never takes focus.
- [ ] Neither window hides when another app is active.
- [ ] Menus and alerts from other apps (for example Safari's File menu, or a Save dialog) draw above the strip and the outline, not under them.
- [ ] Closing the strip with × or ⌘Q quits the app: `pgrep -x next-step` prints nothing.
- [ ] `npm run tauri build` succeeds, and the built `Next Step.app` passes the Safari full-screen check above.

## Code review checklist

- [ ] The AppKit code and the `objc2` dependencies are only under `cfg(target_os = "macos")`, and `panel_spec` compiles on every platform.
- [ ] Every `unsafe` block is in `panel.rs` and has a `// SAFETY:` comment.
- [ ] Both windows get `NonactivatingPanel`, `CanJoinAllSpaces | FullScreenAuxiliary`, `hidesOnDeactivate = false` and the same level; the overlay also gets `IgnoresCycle`.
- [ ] The strip's panel class can become key but not main; the overlay's can become neither.
- [ ] The level is no higher than the status bar level, and matches "Spike result".
- [ ] Panels are made after the windows are placed and before they're shown; the overlay is still shown first and the strip still gets `set_focus()`.
- [ ] The activation policy is unchanged, so the Dock icon stays.
- [ ] No plugin or new crate was added.
- [ ] No React, HTML or CSS file changed.
- [ ] Phase 3b is ticked in `specs/roadmap.md`, `specs/design.md` describes it, and the phase 2 full-screen follow-up is marked fixed.
- [ ] Nothing out of scope was added: no accessory mode, levels above the status bar, several screens, screen-change handling, first-click fix or UI changes.
