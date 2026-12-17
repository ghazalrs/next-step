# Plan: Read the menu bar and the Dock

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-5b-menu-bar-and-dock` and only this spec has changed.
2. Run `npm run check` to confirm the starting point is green.

## 2. Find out how open menus are reported

1. With a throwaway script outside the repo, read the roles, sizes and parents (no names) while each of these is open: a menu from the menu bar, a submenu, a right-click menu in Finder and in TextEdit, and a Dock icon's menu.
2. Write what was found in "Results" in `validation.md`. If an open menu can't be told from a closed one by its size, or can't be read while open, stop and agree a change to the spec.

## 3. Rules and reducing (no system calls)

1. Add `area` to `Element`, and the new roles to `rules.rs`.
2. Add the rule that a menu without a size is not looked into.
3. Let `reduce.rs` take several parts, each with its area and the frame it can show in, and number the elements across all of them.
4. Rust tests with made-up trees: each area and new role, a closed menu, an open submenu, separators, a Dock below the screen, and ids that don't repeat.

## 4. Reading

1. Split `read_window` in `reader.rs` so that one budget covers several starting points.
2. Read the front app's menu bar and open menus, then Apple's icons, the Dock and the window.
3. Find Control Center, Spotlight and the Dock by bundle id. Get the frames of the active screens.
4. Return a result without a window, and mark it `truncated` if the Dock or Apple's icons fail.
5. Rename the command to `read_screen` in `build.rs`, `lib.rs`, `capabilities/inspector.json` and the frontend.

## 5. Inspector

1. Add the "Area" column and the wording for no window.
2. Add "Refresh in 3 seconds". Cancel the wait if the inspector closes.
3. Vitest tests: the area, no window, the delay with fake timers, both buttons off while waiting or reading, and axe.

## 6. Try it on real apps

1. Run `npm run tauri dev` and do the manual checks in `validation.md`.
2. Fill in "Results": number of elements, time taken and anything missing. Don't copy personal content into it.
3. Fix rules that make elements impossible to recognise, with a test for each.

## 7. Housekeeping

1. Add a phase 5b paragraph to "Relation to other specs" in `specs/design.md`, and update the inspector note in the README.
2. Tick phase 5b in `specs/roadmap.md`, and add an item for panels that open from the icons on the right.
3. Run `npm run format` and `npm run format:rust`, then `npm run check`.
4. Run the `changelog` skill before merging.
