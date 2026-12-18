# Validation: Read the menu bar panels

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [ ] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [ ] `npm run tauri build`
- [ ] The new Rust tests cover: the `panel` area, the order of areas, ids that don't repeat, a row scrolled out of a panel, and an open menu in a panel.
- [ ] The new Vitest test covers the `panel` area in the inspector.
- [ ] `git diff main -- src-tauri/Cargo.lock` adds no new packages.
- [ ] After `npm run build`, `ls dist` shows no inspector page.

## Sanity checks

- [ ] Give panels the `window` area: a Rust test fails. Revert it.
- [ ] Treat a panel as visible anywhere on screen instead of within its frame: a Rust test fails. Revert it.

## Manual checks

Run `npm run tauri dev` from an app that has the Accessibility permission. For each panel, press "Refresh in 3 seconds" and open it before the reading.

- [ ] **No panel:** with every panel closed, nothing is in the `panel` area, and the reading takes about as long as in phase 5b.
- [ ] **Wi-Fi:** its heading, the Wi-Fi switch, the networks and "Wi-Fi Settings…" are listed in the `panel` area, after the menu bar icons and before the Dock.
- [ ] **Sound:** the volume slider and the output devices are listed in the `panel` area.
- [ ] **Control Center:** its tiles (such as Wi-Fi, Bluetooth, Focus, Display and Sound) are listed in the `panel` area.
- [ ] **Frames:** for one element in each of the three panels, the frame matches its place on screen to within a few points.
- [ ] **Scrolled list:** if the Wi-Fi list scrolls, a network scrolled out of view is marked as not on screen. If it doesn't scroll, this is written in "Results".
- [ ] **Notification Center:** with the clock's panel open, none of its contents are listed.
- [ ] **Window:** Finder and System Settings still list the same as in phase 5b.
- [ ] **Built app:** no inspector window opens.
- [ ] "Results" below is filled in.

## Code review checklist

- [ ] Only Control Center's windows are read as panels, and no other app's windows.
- [ ] `AXValue` is still read only for static text, and closed menus are still never looked into.
- [ ] Nothing from the screen is logged, saved or sent, and no test or result contains real network or device names.
- [ ] The read command and the inspector still don't exist in a release build, and only the inspector may call the command.
- [ ] One set of limits covers the whole reading, and it runs off the main thread.
- [ ] `reduce.rs` and `rules.rs` make no system calls, and every `unsafe` block has a `// SAFETY:` comment.
- [ ] The strip and the overlay haven't changed.
- [ ] `specs/design.md` and the README are updated, and phase 5c is ticked in `specs/roadmap.md`.
- [ ] Nothing out of scope was added.

## Results

To be filled in during step 6 of the plan.
