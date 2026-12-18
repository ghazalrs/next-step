# Requirements: Read the menu bar panels

Branch: `phase-5c-menu-bar-panels`
Roadmap item: **5c. Read the menu bar panels.** Read the panels that open from Apple's icons on the right of the menu bar, such as the Wi-Fi list. They are windows of Control Center, not menus of the front app, so phase 5b only lists the icons.

## Context

Phase 5b (`specs/2026-12-16-menu-bar-and-dock/`) reads the front app's menu bar, open menus, Apple's menu bar icons and the Dock, and lists them with the front window in one list, each element marked with its area. Phase 7 sends that list to the model, and phase 9 highlights elements from it.

Many tasks happen inside the panels that open from the icons, such as joining a Wi-Fi network, turning on Bluetooth or changing the volume. Phase 5b found that these panels aren't menus: the Wi-Fi panel is an `AXSystemDialog` window of Control Center (`com.apple.controlcenter`), with headings, checkboxes and buttons. Today Next Step lists only the icon.

Checked on macOS 26.5 before writing this spec: with no panel open, Control Center's `AXWindows` is an empty list, so looking for an open panel costs one question.

The panel from the clock belongs to Notification Center, a different app, and shows people's notifications.

## In scope

- **Control Center's open panels:** every window in Control Center's `AXWindows`, read with the same rules as the front window. This covers Wi-Fi, Bluetooth, Sound, Focus, Battery, Display, the Control Center panel itself and the panels its tiles open.
- **Result:**
  - `Area` gains `panel`. The panel window itself isn't listed, just like the front window: its contents are.
  - Order: menu bar (the front app's menus, then Apple's icons), panels, Dock, window. A panel is small and comes before the window, so a long window can't push it out.
  - Elements in a panel are `on_screen` if they overlap the panel's frame, cut down by any scroll area in it, as in the window. For example, networks scrolled out of the Wi-Fi list are marked as not on screen.
  - Open menus inside a panel are listed as in phase 5b, in the `menu` area. Closed menus are still never looked into.
- **No panel:** nothing changes from phase 5b.
- **Failures:** if Control Center doesn't answer, the rest is returned with `truncated: true`, as for Apple's icons today.
- **Limits:** the phase 5 limits (5,000 elements, 60 levels, 2 seconds) still cover the whole reading.
- **Inspector:** shows `panel` in the Area column. No other change. "Refresh in 3 seconds" gives time to open a panel, since clicking the inspector closes it.
- **Privacy:** as in phase 5. Nothing is logged, saved or sent, the value of anything except static text is never read, text fields are only looked into for open menus, and test data is made up.

## Out of scope

- Notification Center (the clock's panel), because it shows people's messages.
- Spotlight's search window, and panels of icons other apps add to the menu bar.
- Leaving out personal names in panels, such as nearby Wi-Fi networks or Bluetooth device names (phase 6, before anything is sent in phase 7).
- Whether a switch is on, a slider's level, or which network is connected (phase 11, if needed).
- Linking a panel to the icon it opened from. macOS doesn't report it, and the model can tell from the names.
- Dialogs that a panel opens in another app, such as the Wi-Fi password prompt.
- Opening panels for the user, or reading again by itself when one opens (phase 10).
- The hidden menu bar in full screen (phase 9), and anything in release builds.
- Any change to the strip or the overlay.

## Decisions

| Decision                  | Choice                                                            | Reason                                                                                                                                    |
| ------------------------- | ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Branch                    | From `main`, after phase 5b is merged                             | Same as earlier phases. Chosen by the user.                                                                                               |
| Which panels              | Every open window of Control Center                               | Covers Wi-Fi, Sound, Bluetooth and the rest with one rule. Notification Center is left out because it shows messages. Chosen by the user. |
| Where they go in the list | A new area, `panel`, after the menu bar icons and before the Dock | Simple, and the model can tell a panel from the window. Matching a panel to its icon isn't reported by macOS. Chosen by the user.         |
| On screen                 | Within the panel's frame, like the window                         | Long lists in a panel scroll, so the same rule as the window fits.                                                                        |
| Manual checks             | Wi-Fi, Sound and Control Center                                   | One with a list, one with a slider, one with many tiles. Chosen by the user.                                                              |
| Native code               | The same hand-declared functions and `objc2` crates               | No new packages, as in phases 5 and 5b.                                                                                                   |
