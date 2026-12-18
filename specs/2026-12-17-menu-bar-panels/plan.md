# Plan: Read the menu bar panels

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-5c-menu-bar-panels` and only this spec has changed.
2. Run `npm run check` to confirm the starting point is green.

## 2. Find out how panels are reported

1. With a throwaway script outside the repo, read the roles, subroles, sizes and number of windows (no names) of Control Center while each of these is open: the Wi-Fi panel, the Sound panel, the Control Center panel, and a panel opened from one of its tiles.
2. Note whether the panel has scroll areas, and whether more than one window is ever listed.
3. Write what was found in "Results" in `validation.md`. If a panel can't be read while it's open, or is listed somewhere other than Control Center's `AXWindows`, stop and agree a change to the spec.

## 3. Reducing (no system calls)

1. Add `Panel` to `Area`, written as `"panel"`.
2. In `reduce.rs`, let a panel's elements show within the panel's frame, cut down by scroll areas, as for the window.
3. Rust tests with made-up trees: a panel's elements get the `panel` area, the order is menu bar, panel, Dock, window, ids don't repeat, a row scrolled out of a panel's list is not on screen, and an open menu in a panel is in the `menu` area.

## 4. Reading

1. In `reader.rs`, after Apple's icons, read every window in Control Center's `AXWindows` as a `panel` part.
2. If Control Center isn't running or doesn't answer, mark the result `truncated` and go on.
3. Update the comments on `read` and `ScreenTree` to name panels.

## 5. Inspector

1. Add `"panel"` to the area type in `src/inspector/screen.ts`.
2. Vitest test: an element in the `panel` area is shown with that area.

## 6. Try it on real apps

1. Run `npm run tauri dev` and do the manual checks in `validation.md`.
2. Fill in "Results": number of elements, time taken and anything missing. Don't copy personal content, such as network or device names, into it.
3. Fix rules that make panel elements impossible to recognise, with a test for each.

## 7. Housekeeping

1. Add a phase 5c paragraph to "Relation to other specs" in `specs/design.md`, and mention panels in the inspector note in the README.
2. Tick phase 5c in `specs/roadmap.md`.
3. Run `npm run format` and `npm run format:rust`, then `npm run check`.
4. Run the `changelog` skill before merging.
