# Validation: Accessibility permission

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [x] `npm ci`
- [x] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [x] `npm run tauri build`
- [x] The new Vitest tests cover: granted, not granted, a failed check, Open Settings, Settings failing to open, continuing automatically, Not now, and axe in the Permission state.
- [x] `git diff main -- src-tauri/Cargo.lock` adds no new packages.

## Sanity checks

- [x] Make the strip skip the permission check on Start: a Vitest test fails. Revert it.
- [x] Remove the cleanup that stops the once-a-second check: the Not now test fails. Revert it.
- [x] Add `overlay` to the windows in `capabilities/default.json`: a Rust test fails. Revert it.

## Manual checks

Use the built app, opened by its path with `open`, not `npm run tauri dev`. Start from `tccutil reset Accessibility com.nextstep.desktop`. The user turns the switch on and off themselves.

- [x] "Spike result" in `requirements.md` is filled in.
- [x] Launching the app shows Ask, with no pop-up from macOS.
- [x] Typing a goal and pressing Start shows the Permission sentence on two lines, with nothing cut off and both buttons fully visible.
- [x] Open Settings opens System Settings at Privacy & Security → Accessibility, and Next Step is in the list.
- [x] The strip then says "Turn on Next Step in the list. Your Mac may ask for your password." and stays visible over System Settings.
- [x] Turning the switch on moves the strip to "Working out the steps" with the typed goal within about 2 seconds, without a click or a restart.
- [x] After quitting and reopening the app, Start goes straight to "Working out the steps".
- [x] After turning the switch off, the next Start shows Permission again.
- [x] Not now returns to an empty goal box with the cursor in it.
- [x] Open Settings works on the first click while another app is active, and when Next Step is over a full-screen app.
- [x] With the keyboard only: Enter submits the goal, Open Settings has the focus ring, and Tab reaches Not now.
- [x] With VoiceOver on, the Permission sentence is read when it appears and again when it changes.
- [x] The README's reset command resets Next Step and leaves other apps' Accessibility permission alone.

## Code review checklist

- [x] `accessibility_granted` never prompts. Only `open_accessibility_settings` makes the official request.
- [x] `open_accessibility_settings` takes no input, and the URL is a constant.
- [x] Both commands are declared in `build.rs` and allowed only for the strip.
- [x] Every `unsafe` block has a `// SAFETY:` comment, and the macOS code is under `cfg(target_os = "macos")`.
- [x] The once-a-second check runs only while the Permission state is showing.
- [x] The wording matches `specs/design.md`, and only theme tokens are used for styling.
- [x] The temporary spike code is gone.
- [x] `specs/design.md` and the README are updated, and phase 4 is ticked in `specs/roadmap.md`.
- [x] Nothing out of scope was added: no tree reading, Screen Recording, onboarding, signing certificate or window resizing.
