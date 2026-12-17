# Validation: Read the menu bar and the Dock

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [ ] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [ ] `npm run tauri build`
- [ ] The new Rust tests cover: each area and new role, closed menus, open submenus, separators, a Dock that is off screen, and ids that don't repeat.
- [ ] The new Vitest tests cover: the area, no window, the 3-second delay, both buttons off while waiting or reading, and axe.
- [ ] `git diff main -- src-tauri/Cargo.lock` adds no new packages.
- [ ] After `npm run build`, `ls dist` shows no inspector page.

## Sanity checks

- [ ] Let closed menus be looked into: a Rust test fails. Revert it.
- [ ] Give every area the same name: a Rust test fails. Revert it.
- [ ] Remove the 3-second delay: a Vitest test fails. Revert it.

## Manual checks

Run `npm run tauri dev` from an app that has the Accessibility permission.

- [ ] **Menu bar:** with Finder in front, Refresh lists the Apple menu, Finder, File, Edit, View, Go, Window and Help, in the `menu bar` area.
- [ ] **Closed menus:** with no menu open, the list has no menu items.
- [ ] **Open menu:** press "Refresh in 3 seconds" and open Finder's View menu. Its visible items are listed as `menu item` in the `menu` area, and no other menu's items are.
- [ ] **Submenu:** the same with a submenu open lists both levels.
- [ ] **Right-click menus:** tried in Finder, in TextEdit and on a Dock icon. Each is listed, or the gap is written in "Results".
- [ ] **Apple's icons:** Wi-Fi, Control Center and the clock are listed as `menu bar icon` with recognisable names.
- [ ] **Dock:** Finder, System Settings (if it's in the Dock) and the Trash are listed as `dock icon`, with the right names.
- [ ] **Frames:** for one menu name, one icon on the right, one open menu item and one Dock icon, the frame matches its place on screen to within a few points.
- [ ] **Hidden Dock:** with another app in full screen, or with the Dock set to hide, the Dock's icons are marked as not on screen.
- [ ] **No window:** for an app with no open window, the menu bar and the Dock are listed and the inspector says there is no open window.
- [ ] **Window:** System Settings and Safari still list the same kinds of elements as in phase 5, and typed text still doesn't appear.
- [ ] **Long page:** a page with 4,000 links comes back within about 2 seconds, marked as cut short, with the menu bar and the Dock complete.
- [ ] **Built app:** no inspector window opens.
- [ ] "Results" below is filled in.

## Code review checklist

- [ ] No name is asked for inside a menu that isn't open.
- [ ] `AXValue` is still read only for static text.
- [ ] Nothing from the screen is logged, saved or sent, and no test contains real screen content.
- [ ] The read command and the inspector still don't exist in a release build, and only the inspector may call the command.
- [ ] One set of limits covers the whole reading, and it runs off the main thread.
- [ ] `reduce.rs` and `rules.rs` make no system calls, and every `unsafe` block has a `// SAFETY:` comment.
- [ ] The strip and the overlay haven't changed.
- [ ] `specs/design.md` and the README are updated, phase 5b is ticked in `specs/roadmap.md`, and the panels item is listed there.
- [ ] Nothing out of scope was added.

## Results

_To be filled in during sections 2 and 6 of `plan.md`._
