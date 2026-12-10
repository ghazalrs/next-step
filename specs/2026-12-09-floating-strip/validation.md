# Validation: Floating strip

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [x] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] The GitHub Actions CI workflow passes on the pull request.
- [x] The Vitest strip tests and the axe checks for both states are among the passing tests.
- [x] The Rust tests for `strip_position` (1×, 2×, below the menu bar, narrow screen, multi-monitor offset) and the window config are among the passing tests.

## Sanity checks

- [x] Remove `aria-label` from the close button: the axe tests fail (`button-name`). Revert it.
- [x] Remove the hidden `<label>` from the goal input: the tests that find the box by its label fail. (axe alone doesn't catch this, because it accepts the placeholder as a name.) Revert it.
- [x] Stop trimming the goal before showing it: the "trimmed goal" test fails. Revert it.
- [x] Change `TOP_GAP` in `strip_position` from 12 to 0: a Rust placement test fails. Revert it.
- [x] Set `alwaysOnTop` to `false` in `tauri.conf.json`: the Rust config test fails. Revert it.

## Manual checks

Run `npm run tauri dev` unless stated otherwise.

- [ ] The strip appears centred at the top of the main screen, just below the menu bar, as a rounded pill with no title bar, no square shadow or corners, and the desktop visible through it.
- [ ] The text box has focus at launch, so you can type straight away.
- [ ] Clicking another app (for example Finder or Safari) leaves the strip on top.
- [ ] Switching to another Space with Ctrl+→ keeps the strip visible.
- [ ] The strip can't be dragged or resized, and clicks just outside it reach the app underneath.
- [ ] Typing a goal and pressing Enter shows three dots brightening in turn, then "Working out the steps for "…"". Cancel brings back an empty, focused text box.
- [ ] The × button quits the app, and ⌘Q does too.
- [ ] Every control can be reached with Tab and used with Enter or Space, and each button shows a visible amber focus ring. The text box shows its cursor and no ring.
- [ ] With VoiceOver on (⌘F5), the region "Next Step", the text box's name (also after typing), Start, "Close Next Step", Cancel and the "Working out the steps" sentence are all read clearly.
- [ ] The text is readable over a white window, a dark window and a busy wallpaper, in both light and dark mode (System Settings → Appearance). If it isn't over white, raise the tint as `specs/design.md` describes.
- [ ] With "Reduce motion" on (System Settings → Accessibility → Display), the working dots stay still.
- [ ] With "Increase contrast" on (System Settings → Accessibility → Display), the strip is darker and its border stronger.
- [ ] On a Retina screen and, if available, an external non-Retina screen set as main, the strip is centred correctly.
- [ ] `npm run tauri build` succeeds, and the built `Next Step.app` behaves the same.

## Code review checklist

- [ ] The window config matches `requirements.md`: label `main`, 630×60, not resizable, frameless, transparent, no shadow, always on top, visible on all workspaces, no `windowEffects`, and `macOSPrivateApi` with the `macos-private-api` Cargo feature.
- [ ] The capability adds only `core:window:allow-close`.
- [ ] `strip_position` is pure, and the `setup` hook still shows the window if there's no monitor.
- [ ] Theme colours and sizes are defined once in `src/styles.css` and match the "Look" table in `specs/design.md`. Components use tokens rather than raw values.
- [ ] Layout uses logical utilities (`ps-`/`pe-`, `ms-`/`me-`, `text-start`). There are no left/right-specific classes.
- [ ] The wording matches `specs/design.md` exactly: "What would you like to do?", "Start", "Close Next Step", "Working out the steps for …", "Cancel".
- [ ] `specs/tech-stack.md` lists Tailwind CSS v4 and `axe-core`.
- [ ] Phase 2 is renamed and ticked in `specs/roadmap.md`.
- [ ] Nothing out of scope was added: no overlay, permission checks, capture, model calls, dragging, fit-to-content sizing, Dock hiding or global shortcut.
