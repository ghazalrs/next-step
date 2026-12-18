# Requirements: Read the menu bar and the Dock

Branch: `phase-5b-menu-bar-and-dock`
Roadmap item: **5b. Read the menu bar and the Dock.** Read the front app's menu bar, any open menu, and the Dock, in the same form as phase 5. Many tasks start there, such as opening System Settings to change the wallpaper, so it's needed before planning in phase 7.

## Context

Phase 5 reads the front window of the last app that isn't Next Step (`src-tauri/src/screen/`) and shows it in the inspector. This phase adds what is around the window. Phase 7 sends the combined list to the model, and phase 9 highlights elements from it.

Checked on macOS 26.5 before writing this spec:

- **Closed menus can be read.** They have 344 to 549 elements per app, some of them personal, such as Safari's history. A closed menu and its items have a size of 0 × 0.
- **The app's own menus** are in its `AXMenuBar` attribute, as `AXMenuBarItem` elements with a title and a frame.
- **The icons on the right** belong to other processes. Apple's are in the `AXExtrasMenuBar` of `com.apple.controlcenter` and `com.apple.Spotlight`. Most are named by their description, which can include a status, such as whether Wi-Fi is connected.
- **The Dock** is an app of its own, `com.apple.dock`, holding a list of `AXDockItem` elements: apps, minimized windows, the Trash and separators. On a full-screen Space its frame is just below the screen.

Checked at the start of the work: an open menu has a size, and is listed inside whatever it was opened from, such as a menu's name, a Dock icon, a list or a text area. Separators are menu items with no name.

## In scope

- **The front app's menu bar:** the name and place of each menu, the Apple menu included.
- **Open menus:** the items of any menu that is open, with open submenus. This covers menus from the menu bar, and right-click menus in the front app or on a Dock icon, where macOS reports them.
- **Apple's icons** on the right of the menu bar, from Control Center and Spotlight.
- **The Dock:** apps, folders, minimized windows and the Trash. Separators are dropped.
- **Result:** one list, as in phase 5, with these changes:
  - `Element` gains `area`: `window`, `menu bar`, `menu` or `dock`.
  - New roles: `menu` for a menu's name in the menu bar, `menu bar icon` for an icon on the right, and `dock icon`. Items in an open menu are `menu item`.
  - Elements are read and listed in this order: menu bar, Dock, window. An open menu's items come right after what it was opened from, one level deeper. The small parts come first, so a very long window can't push them out.
- **Closed menus are never read.** The reader asks a menu for its size, and goes no further if it has none. No item name is asked for. Inside a text field only menus are looked at, because its right-click menu is listed beside the typed text.
- **On screen:** elements outside the window are `on_screen` if they overlap a screen. A hidden Dock, or the Dock on a full-screen Space, is listed as not on screen.
- **No window:** an app with no open window is no longer an error. The result has the menu bar and the Dock, and `window` is `null`. `noWindow` is removed.
- **Failures:** if the Dock or Apple's icons can't be read, the rest is still returned, with `truncated: true`. If the front app doesn't answer, the error is `notResponding`, as before.
- **Limits:** the phase 5 limits (5,000 elements, 60 levels, 2 seconds) cover everything together.
- **Inspector:**
  - A "Refresh in 3 seconds" button beside Refresh, so there's time to open a menu. Both buttons are off until the reading is done, and the status line says it's waiting.
  - An "Area" column.
  - "No open window" in the status line when there is none.
- **Naming:** the command `read_front_window` becomes `read_screen`, because it now reads more than a window. Only the inspector may call it.
- **Privacy:** as in phase 5. Nothing is logged, saved or sent, the value of anything except static text is never read, and test data is made up.

## Out of scope

- The items of closed menus, and opening menus for the user.
- Icons that other apps add to the menu bar.
- Panels that open from the icons on the right, such as the Wi-Fi list. They are windows of Control Center, not menus. Note in the results what macOS reports, and add a roadmap item.
- Whether a menu item is available or ticked, its keyboard shortcut, and whether a Dock app is running or has a badge (phase 11, if needed).
- Icons on the desktop, and other windows of the front app.
- Leaving out personal names, such as minimized window titles or the network name (phase 6, before anything is sent in phase 7).
- Highlighting, display scaling and several screens beyond `on_screen` (phase 9).
- Reading again by itself when a menu opens (phase 10).
- Any change to the strip or the overlay, and anything in release builds.
- Windows and Android.

## Decisions

| Decision           | Choice                                              | Reason                                                                                                    |
| ------------------ | --------------------------------------------------- | --------------------------------------------------------------------------------------------------------- |
| Branch             | From `main`, after phase 5 is merged                | Same as earlier phases.                                                                                   |
| Closed menus       | Not read                                            | Only what is visible is read. Closed menus hold history and recent files. Chosen by the user.             |
| Icons on the right | Apple's only                                        | Wi-Fi tasks start there. Asking every running app is slower and reads unrelated apps. Chosen by the user. |
| Capturing a menu   | "Refresh in 3 seconds"                              | Clicking Refresh is expected to close the menu. Needs no new package. Chosen by the user.                 |
| Right-click menus  | Listed where macOS reports them                     | Many tasks use them. Gaps are written down, not worked around. Chosen by the user.                        |
| Shape              | The same flat list, with an `area`                  | The model and the highlighter get one list, with ids that are unique in it.                               |
| No window          | Not an error                                        | Opening something from the Dock or a menu is the natural next step when no window is open.                |
| Native code        | The same hand-declared functions and `objc2` crates | No new packages, as in phase 5.                                                                           |
