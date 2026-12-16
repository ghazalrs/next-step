# Requirements: Show over full-screen apps

Branch: `phase-3b-full-screen-apps`
Roadmap item: **3b. Show over full-screen apps.** Make the strip and the overlay appear on another app's full-screen Space, probably by turning both into non-activating macOS panels. Start with a short spike, since simpler window settings didn't work in phase 2.

## Context

Phases 2 and 3 left two windows, both declared in `src-tauri/tauri.conf.json` and placed and shown in `setup` in `src-tauri/src/lib.rs`:

- the **strip** (label `main`): frameless, transparent, always on top, visible on all workspaces, and focused at launch so the user can type their goal
- the **overlay** (label `overlay`): full screen, transparent, click-through (`set_ignore_cursor_events(true)`), never focusable, shown before the strip so the strip sits above it

Both follow the user across ordinary Spaces, but neither shows on another app's **full-screen Space** (for example Safari after the green button). The phase 2 follow-up in `specs/2026-12-09-floating-strip/validation.md` records what didn't help on its own: adding the full-screen auxiliary collection behaviour, and running as an accessory app with no Dock icon.

macOS only lets a window from another app appear on a full-screen Space if it is an `NSPanel` with the **non-activating** style (`NSWindowStyleMask::NonactivatingPanel`) and the **full-screen auxiliary** collection behaviour, at a high enough window level. Non-activating also matters for the user: clicking a normal window activates its app, which can make the full-screen app leave its Space. `NonactivatingPanel` only works on an `NSPanel`, and Tauri (through tao) creates `NSWindow`s, so the window's class has to be changed to an `NSPanel` subclass at runtime.

Tauri 2.13 gives `WebviewWindow::ns_window()` for the native window pointer. The `objc2` 0.6 and `objc2-app-kit` 0.3 crates are already in `Cargo.lock` through Tauri, so they can be added as direct macOS-only dependencies without pulling in anything new.

This matters for the mission: the guided loop has to work wherever the user is, and many non-technical users run apps full screen without knowing it. Later phases rely on both windows being visible: phase 8 shows steps in the strip and phase 9 highlights targets with the overlay.

## In scope

- **Spike first.** A time-boxed spike (about half a day) that turns only the strip into a non-activating panel and checks it over Safari in full screen. Its result is written into this spec under "Spike result" before the rest is built: what worked, the window level used, and anything that surprised us. If the spike can't make the strip show over full-screen Safari while keeping the Dock icon, stop and re-spec with the user rather than build further.
- **Native code:** a new `src-tauri/src/panel.rs`, macOS only, written with `objc2` and `objc2-app-kit` (no plugin). It defines two `NSPanel` subclasses and swaps each window's class at runtime:
  - `NextStepStripPanel`: `canBecomeKeyWindow` returns `true`, so the strip still takes typing; `canBecomeMainWindow` returns `false`.
  - `NextStepOverlayPanel`: `canBecomeKeyWindow` and `canBecomeMainWindow` both return `false`.
- **Panel settings**, applied to both windows in `setup`, after placing and before showing:
  - the `NonactivatingPanel` style mask bit added, keeping the existing borderless style
  - collection behaviour `CanJoinAllSpaces | FullScreenAuxiliary | Stationary`, plus `IgnoresCycle` for the overlay so it stays out of window cycling
  - the window level: the lowest one that works, tried in this order: floating (`NSFloatingWindowLevel`, what `alwaysOnTop` gives now), then status bar (`NSStatusWindowLevel`). Both windows use the same level, and the strip still sits above the overlay because the overlay is shown first. Going above the status bar level needs the user's say-so.
  - `hidesOnDeactivate` set to `false`, so neither panel disappears when another app is active
- **Pure, testable settings:** a function `panel_spec(label: &str) -> Option<PanelSpec>` in `panel.rs`, compiled on every platform, that returns what each window should get (can become key, level, joins all Spaces, full-screen auxiliary, ignores cycle). The AppKit code only reads from it.
- **Existing behaviour kept:** the strip is still focused at launch and takes typing; the overlay still lets every click, scroll and hover through and never takes focus; closing the strip (× or ⌘Q) still quits the app; both windows still follow ordinary Spaces.
- **Safe closing:** `restore_window` gives a window its original class back on `CloseRequested`, before WebKit removes its observers. Without this, closing the strip crashes the app.
- **First click:** `"acceptFirstMouse": true` on the strip, so its buttons work while another app is active. Planned for phase 8, but the panel change made the buttons ignore every click, so it moved here.
- **Dock icon kept:** the app stays a regular app with a Dock icon and a ⌘-Tab entry, so users can find and quit it.
- **Non-macOS builds** still compile: `panel.rs`'s AppKit code and the new dependencies are behind `cfg(target_os = "macos")`.
- **Tests:** Rust unit tests for `panel_spec`.

## Out of scope

- Hiding the Dock icon or switching to the accessory activation policy (only if the spike proves it's required, after asking the user).
- Window levels above the status bar level, such as screen saver.
- Several screens: the overlay still covers the main screen only (phase 9).
- Reacting to screen changes after launch, or re-placing windows when a full-screen Space is entered.
- Drawing over the menu bar or the Dock themselves.
- Any change to the strip's or the overlay's pages, look or behaviour in React.
- Windows and Android equivalents.

## Spike result

Run on 2026-12-11, strip only, with `npm run tauri dev`.

- **It works at the floating level, with the Dock icon kept.** With TextEdit in full screen (View → Enter Full Screen), the window server listed the strip as on screen on TextEdit's Space at layer 3 (`NSFloatingWindowLevel`), next to TextEdit's own windows. Before the change it wasn't there. No status bar level and no accessory mode were needed.
- **Checked over TextEdit, not Safari.** Claude's computer use can't press keys or menu items in Safari, so the spike used TextEdit, another native full-screen app. The Safari check is still in `validation.md`.
- **Checked through the window list, not by eye.** The result comes from `CGWindowListCopyWindowInfo` with on-screen windows only. Typing into the strip, and whether clicking it keeps the full-screen app on its Space, still need the manual checks.
- **The class swap fits in memory, but isn't safe on close.** Found on 2026-12-15: it discards WebKit's observers on the window, so closing the strip crashes. Fixed with `restore_window`; see "Findings" in `validation.md`. `NSPanel` adds no instance variables to `NSWindow` (`panel_classes_fit_in_a_window` checks this), and the app launched and ran normally. Tauri's window subclass loses its method overrides, as `make_panel`'s safety comment lists, none of which these windows need.
- **Both windows, after section 4:** on the desktop Space, the strip and the overlay are both listed on screen at layer 3. The overlay wasn't checked on a full-screen Space, because the relaunch left that Space and computer use couldn't switch back without taking over the screen.
- **The first-click issue got worse, then was fixed.** With the panel change alone, strip buttons ignored every click once another app had been active. `acceptFirstMouse` fixes that and the original phase 2 issue.

## Decisions

| Decision            | Choice                                                                                        | Reason                                                                                                                                   |
| ------------------- | --------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Panel code          | Own code in `src-tauri/src/panel.rs` with `objc2` and `objc2-app-kit`, no plugin              | Both crates already come with Tauri, so there's no new dependency, and every native call is ours to read and review. Chosen by the user. |
| Making a panel      | Swap the window's class at runtime to an `NSPanel` subclass                                   | `NonactivatingPanel` only works on `NSPanel`, and Tauri creates `NSWindow`s.                                                             |
| Spike               | A time-boxed spike on this branch, strip only, over full-screen Safari, recorded in this spec | Phase 2 showed simpler settings don't work, so the approach is proved before it's built out. Chosen by the user.                         |
| If the spike fails  | Stop and re-spec with the user                                                                | Avoids building on an approach that doesn't work.                                                                                        |
| Window level        | The lowest that works: floating first, then status bar; the same for both windows             | Higher levels cover system UI such as alerts and menus. Chosen by the user.                                                              |
| Dock icon           | Kept (regular activation policy)                                                              | Users can find and quit the app. Accessory mode didn't help in phase 2 anyway. Chosen by the user.                                       |
| Strip focus         | Strip panel can become key, never main                                                        | The user types their goal into it, and the full-screen app keeps its Space. Clicking it does still activate Next Step.                   |
| Overlay focus       | Overlay panel can never become key or main, and ignores window cycling                        | Matches phase 3: it never takes focus or shows in window cycling.                                                                        |
| Testable part       | A pure `panel_spec(label)` holds the settings; the AppKit code only applies them              | Unit tests can check the settings without a screen, like `strip_position` and `overlay_rect`.                                            |
| Platforms           | AppKit code and dependencies only under `cfg(target_os = "macos")`                            | Keeps the crate building elsewhere for the later Windows work.                                                                           |
| Closing             | Restore the original window class on `CloseRequested`                                         | WebKit's observers are tied to that class. Chosen by the user on 2026-12-15.                                                             |
| First click         | `acceptFirstMouse` on the strip                                                               | Buttons must work while another app is active. Moved from phase 8 by the user on 2026-12-15.                                             |
| Showing the desktop | `Stationary` on both windows                                                                  | Clicking the wallpaper slides other windows aside, and the user still needs the instructions.                                            |
