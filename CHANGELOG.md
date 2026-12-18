# Changelog

All notable changes to this project, newest first.

## 2026-12-17

- Next Step can now also read the front app's menu bar, any open menu, Apple's menu bar icons and the Dock (phase 5b), in the same form as the front window, and marks each element with where it is. Open menus are read wherever they appear, including submenus and right-click menus in Finder, TextEdit and the Dock. Closed menus are never looked into, and text fields are only looked into for an open menu, so typed text still isn't read. The menu bar and Dock are read before the window, so they stay complete when a large page is cut short. Tests cover the new areas, closed menus and what's marked as on screen.
- The inspector now shows each element's area, says when there's no open window, and has a "Refresh in 3 seconds" button so a menu can be opened before the reading.
- Recorded what's still missing in the phase 5b results: the hidden menu bar in full screen is still marked as on screen, apps like VS Code give nothing from their window, and minimized window titles in the Dock can be personal.
- Added phase 5c to the roadmap: reading the panels that open from Apple's menu bar icons, such as the Wi-Fi list.

## 2026-12-16

- Added the Accessibility permission step (phase 4). When the user presses Start without the permission, the strip explains why it's needed, and "Open Settings" opens the Accessibility list in System Settings with Next Step in it. Once the user turns it on, the strip carries on by itself with the goal they typed. Tests cover the new state, the checks and which window may use them.
- Limited the app's own commands to the strip, so the overlay can't call them.
- Changed the README's permission reset commands to reset only Next Step instead of every app, and explained why permissions should be tested on the built app rather than with `npm run tauri dev`.
- Next Step can now read the front window of the app the user is working in (phase 5) and turn it into a short list of controls and visible text, each with its role, name and position. It reads the last app that wasn't Next Step, stops after 5,000 elements or 2 seconds, and never reads what people type in text fields. Nothing it reads is saved or sent. Tests cover what may be read, how things are named, the limits and the remembered app.
- Added an inspector window that shows this list. It opens with `npm run tauri dev`, and neither it nor the reading code is in release builds yet.
- Added phase 5b to the roadmap: reading the menu bar and the Dock, which many tasks start from.

## 2026-12-15

- Fixed a crash when closing the strip with ×, caused by turning it into a panel.
- The strip's buttons now work on the first click while another app is active. Before, the first click only brought Next Step forward, and the panel change had stopped the buttons working at all.
- The strip and the overlay now stay in place when the user clicks the wallpaper, which makes macOS slide other windows aside.
- Added notes to the roadmap for two known issues: clicking the strip still makes Next Step the active app (phase 5), and switching to it with ⌘-Tab leaves a full-screen app (phase 13).

## 2026-12-11

- Made the strip and the overlay show over other apps' full-screen windows (phase 3b) by turning both into non-activating macOS panels. The strip still takes typing, the overlay still never takes focus, and the app keeps its Dock icon. Tests cover each window's panel settings.

## 2026-12-10

- Built the click-through overlay (phase 3): a transparent window over the whole main screen that draws a pulsing amber outline, with a steady glow when "Reduce motion" is on. Clicks, scrolling and typing still reach the apps underneath. For now the outline surrounds a fixed test rectangle. Tests cover its position and look, the window config, its placement and its lack of permissions.
- Closing the strip now quits the whole app, so the overlay is never left running on its own.
- Added phase 3b to the roadmap: showing the strip and overlay over full-screen apps, which doesn't work yet.

## 2026-12-09

- Added the design spec for the floating strip (`specs/design.md`): one see-through strip at the top centre of the screen that shows one sentence at a time, with its look, nine states, wording and accessibility rules, measured from the chosen prototype.
- Built the floating strip (phase 2), replacing the side panel planned at first: a frameless, transparent, always-on-top window centred below the menu bar on every Space. It asks "What would you like to do?" and, after Start, shows a placeholder "Working out the steps" state with animated dots and Cancel. Styled with Tailwind CSS v4 theme tokens, with tests for placement, the window config, both states and axe accessibility checks.
- Reworded the mission's audience to "any non-technical user".
- Added the spec for phase 3, the click-through overlay: a second full-screen, transparent window above every app that draws the amber test highlight at fixed coordinates while clicks, scrolling and typing still reach the apps underneath and the strip.

## 2026-12-08

- Added a README describing Next Step, how it works, its architecture, privacy approach and platform plans.
- Added the project constitution in `specs/`: the mission, the tech stack, and a roadmap of small build phases.
- Set up the desktop app (phase 1): a Tauri 2 + React + TypeScript app that opens a "Next Step" window, with type-checking, linting, formatting and tests for both TypeScript and Rust, one `npm run check` command, and CI on macOS.

## 2026-12-07

- Added Claude Code skills for writing feature specs and keeping this changelog.
