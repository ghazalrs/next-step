# Validation: Read the accessibility tree

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [x] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] `npm run tauri build`
- [x] The new Rust tests cover: kept and dropped roles, each source of a label, repeated text, long labels, `on_screen`, the attributes read for each role, the remembered app, and the limits.
- [x] The new Vitest tests cover: a result, an empty label, a cut-short result, each error, Refresh, nothing read before Refresh, and axe.
- [x] `git diff main -- src-tauri/Cargo.lock` adds no new packages.
- [x] After `npm run build`, `ls dist` shows no inspector page.

## Sanity checks

- [x] Allow the value to be read for text fields: a Rust test fails. Revert it.
- [x] Let Next Step replace the remembered app: a Rust test fails. Revert it.
- [x] Add `main` to the windows in `capabilities/inspector.json`: a Rust test fails. Revert it.

## Manual checks

Run `npm run tauri dev` from an app that has the Accessibility permission, unless stated otherwise.

- [x] The inspector opens with the app, and shows nothing until Refresh is pressed.
- [x] **System Settings:** with it in front, press Refresh. The inspector names System Settings, not Next Step, and the "Wallpaper" row is listed with its name.
- [x] **System Settings, scrolling:** a sidebar row that is scrolled out of view is marked as not on screen. After scrolling to it and refreshing, it isn't.
- [x] **Finder, TextEdit and Safari** each give a recognisable list: three controls picked by eye in each window are listed with the right role and name.
- [x] **Frames:** for three elements in different corners of a window, the frame matches their place on screen to within a few points.
- [x] **Typed text:** text typed in TextEdit and in a Safari text field, and a made-up password in a password field, don't appear anywhere in the inspector.
- [x] Clicking the strip, then Refresh, still reads the app used before.
- [x] Switching from one app to another, then Refresh, reads the newer one.
- [x] With every window of the front app closed, the inspector says the app has no window.
- [x] Without the permission, the inspector says so, and nothing crashes.
- [x] A long web page in Safari comes back within about 2 seconds, and is marked as cut short if a limit was reached. The strip stays usable meanwhile.
- [x] Closing the inspector leaves the strip running. Closing the strip quits the app.
- [x] **Built app:** no inspector window opens.
- [x] "Results" below is filled in.

## Code review checklist

- [x] `AXValue` is read only for static text, and only through the function that lists the allowed attributes.
- [x] Nothing from the screen is logged, saved or sent, and no test contains real screen content.
- [x] The read command and the inspector window don't exist in a release build.
- [x] Only the inspector may call the read command.
- [x] Reading runs off the main thread, with the limits in `requirements.md`.
- [x] `reduce.rs` makes no system calls and compiles on every platform. The macOS code is under `cfg(target_os = "macos")`, and every `unsafe` block has a `// SAFETY:` comment.
- [x] The strip and the overlay haven't changed.
- [x] `specs/design.md` and the README are updated, phase 5 is ticked in `specs/roadmap.md`, and phase 5b is listed there.
- [x] Nothing out of scope was added: no menu bar or Dock reading, password guard, model calls, highlighting, live updates or control states.

## Results

Read on 2026-12-16 with made-up content.

| App                 | Elements | Time       | Missing or unclear                                             |
| ------------------- | -------- | ---------- | -------------------------------------------------------------- |
| System Settings     | 53       | 120–318 ms | The "Start Using iCloud" row is only called "1", its badge     |
| Finder (list view)  | 54       | 77–130 ms  | Column headers are listed twice, because Finder has them twice |
| TextEdit            | 7        | 38 ms      | The text area has no name                                      |
| Safari, short page  | 59       | 101 ms     | Nothing                                                        |
| Safari, 4,000 links | 2,497    | 761 ms     | Cut short at the 5,000-element limit, as intended              |

Fixed after the first reading, each with a test:

- Finder's file rows had no name. They now use the file's name (`AXFilename`), not the text in the field.
- The close, minimize and full-screen buttons had no name. They now get a standard one.

How some checks were done:

- Safari was first read by a temporary test, since removed, because it was in full screen. It was read again in the inspector once it was out of full screen.
- Long page: a script pressed Refresh and set the strip's text 30 times during the read. The strip took every one, in 7 ms or less.
- The strip was made the active app by a script instead of a click.
- "No window" used a small test app without windows.
- Typed text: typed into TextEdit by a tool, and by hand into the text and password fields of a Safari test page. The inspector listed only the fields' names.
