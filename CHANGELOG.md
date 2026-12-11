# Changelog

All notable changes to this project, newest first.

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
