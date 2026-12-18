# Validation: Read the menu bar and the Dock

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [x] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] `npm run tauri build`
- [x] The new Rust tests cover: each area and new role, closed menus, open submenus, separators, a Dock that is off screen, and ids that don't repeat.
- [x] The new Vitest tests cover: the area, no window, the 3-second delay, both buttons off while waiting or reading, and axe.
- [x] `git diff main -- src-tauri/Cargo.lock` adds no new packages.
- [x] After `npm run build`, `ls dist` shows no inspector page.

## Sanity checks

- [x] Let closed menus be looked into: a Rust test fails. Revert it.
- [x] Give every area the same name: a Rust test fails. Revert it.
- [x] Remove the 3-second delay: a Vitest test fails. Revert it.

## Manual checks

Run `npm run tauri dev` from an app that has the Accessibility permission.

- [x] **Menu bar:** with Finder in front, Refresh lists the Apple menu, Finder, File, Edit, View, Go, Window and Help, in the `menu bar` area.
- [x] **Closed menus:** with no menu open, the list has no menu items.
- [x] **Open menu:** press "Refresh in 3 seconds" and open Finder's View menu. Its visible items are listed as `menu item` in the `menu` area, and no other menu's items are.
- [x] **Submenu:** the same with a submenu open lists both levels.
- [x] **Right-click menus:** tried in Finder, in TextEdit and on a Dock icon. Each is listed, or the gap is written in "Results".
- [x] **Apple's icons:** Wi-Fi, Control Center and the clock are listed as `menu bar icon` with recognisable names.
- [x] **Dock:** Finder, System Settings (if it's in the Dock) and the Trash are listed as `dock icon`, with the right names.
- [x] **Frames:** for one menu name, one icon on the right, one open menu item and one Dock icon, the frame matches its place on screen to within a few points.
- [x] **Hidden Dock:** with another app in full screen, or with the Dock set to hide, the Dock's icons are marked as not on screen.
- [x] **No window:** for an app with no open window, the menu bar and the Dock are listed and the inspector says there is no open window.
- [x] **Window:** System Settings and Safari still list the same kinds of elements as in phase 5, and typed text still doesn't appear.
- [x] **Long page:** a page with 4,000 links comes back within about 2 seconds, marked as cut short, with the menu bar and the Dock complete.
- [x] **Built app:** no inspector window opens.
- [x] "Results" below is filled in.

## Code review checklist

- [x] No name is asked for inside a menu that isn't open.
- [x] `AXValue` is still read only for static text.
- [x] Nothing from the screen is logged, saved or sent, and no test contains real screen content.
- [x] The read command and the inspector still don't exist in a release build, and only the inspector may call the command.
- [x] One set of limits covers the whole reading, and it runs off the main thread.
- [x] `reduce.rs` and `rules.rs` make no system calls, and every `unsafe` block has a `// SAFETY:` comment.
- [x] The strip and the overlay haven't changed.
- [x] `specs/design.md` and the README are updated, phase 5b is ticked in `specs/roadmap.md`, and the panels item is listed there.
- [x] Nothing out of scope was added.

## Results

Read on 2026-12-16 on macOS 26.5, with made-up documents and pages.

**How menus are reported.** An open menu has a size, and its items are inside whatever it was opened from. A closed one is 0 × 0.

| Opened from                          | Listed inside                   | Items listed |
| ------------------------------------ | ------------------------------- | ------------ |
| Finder's View menu                   | The menu's name in the menu bar | 20           |
| TextEdit's Edit menu, with a submenu | The menu's name, then the item  | 23           |
| Right-click on a file in Finder      | The file list                   | 29           |
| Right-click in TextEdit              | The text area                   | 13           |
| Right-click on a Dock icon           | The Dock icon                   | 18           |

**Readings without a menu open:**

| App                       | Elements | Time   | Notes                                 |
| ------------------------- | -------- | ------ | ------------------------------------- |
| Finder                    | 95       | 251 ms | No menu items listed                  |
| System Settings           | 93       | 307 ms | 53 in the window, as in phase 5       |
| Test app without a window | 36       | 70 ms  | "No open window"                      |
| Safari, short page        | 92       | 217 ms | No filled-in text listed              |
| Safari, 4,000 links       | 2,509    | 872 ms | Cut short; menu bar and Dock complete |
| Visual Studio Code        | 44       | 202 ms | Nothing from its window, see below    |

**Known gaps:**

- In full screen, the menu bar is hidden until the pointer reaches the top, but its menus are still marked as on screen. macOS gives them the same frames as when it shows. The Dock is marked correctly. Phase 9 needs to know this before it points at a menu.
- Visual Studio Code's window gives no elements. It's one of the Chrome-based apps that keep accessibility off until asked, which phase 5 left out of scope.
- The Wi-Fi panel is an `AXSystemDialog` window of Control Center, with headings, checkboxes and buttons. Phase 5c in the roadmap covers it.
- Minimized windows appear in the Dock with their titles, which can be personal. Phase 6 has to deal with that before phase 7 sends anything.
- A right-click menu on plain text that can't be edited wasn't tried. The reader doesn't look inside static text.

**How some checks were done:**

- The development build ran against the development server, in a wrapper app, so that a script could press the inspector's buttons and open the menus.
- Frames were drawn over captures of small parts of the screen: the Edit menu, two of its items, the Control Center icon, and the Safari and Messages Dock icons. All matched.
- The hidden Dock was checked with Safari and Visual Studio Code in full screen, not with the Dock set to hide.
