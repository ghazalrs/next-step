# Validation: Accessibility permission

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [ ] `npm run check` (build, type-check, lint, format check, Vitest, `cargo fmt --check`, clippy with `-D warnings`, `cargo test`)
- [ ] `npm run tauri build`
- [ ] The new Vitest tests cover: granted, not granted, a failed check, Open Settings, Settings failing to open, continuing automatically, Not now, and axe in the Permission state.
- [ ] `git diff main -- src-tauri/Cargo.lock` adds no new packages.

## Sanity checks

- [ ] Make the strip skip the permission check on Start: a Vitest test fails. Revert it.
- [ ] Remove the cleanup that stops the once-a-second check: the Not now test fails. Revert it.
- [ ] Add `overlay` to the windows in `capabilities/default.json`: a Rust test fails. Revert it.

## Manual checks

Use the built app, opened by its path with `open`, not `npm run tauri dev`. Start from `tccutil reset Accessibility com.nextstep.desktop`. The user turns the switch on and off themselves.

- [ ] "Spike result" in `requirements.md` is filled in.
- [ ] Launching the app shows Ask, with no pop-up from macOS.
- [ ] Typing a goal and pressing Start shows the Permission sentence on two lines, with nothing cut off and both buttons fully visible.
- [ ] Open Settings opens System Settings at Privacy & Security → Accessibility, and Next Step is in the list.
- [ ] The strip then says "Turn on Next Step in the list. Your Mac may ask for your password." and stays visible over System Settings.
- [ ] Turning the switch on moves the strip to "Working out the steps" with the typed goal within about 2 seconds, without a click or a restart.
- [ ] After quitting and reopening the app, Start goes straight to "Working out the steps".
- [ ] After turning the switch off, the next Start shows Permission again.
- [ ] Not now returns to an empty goal box with the cursor in it.
- [ ] Open Settings works on the first click while another app is active, and when Next Step is over a full-screen app.
- [ ] With the keyboard only: Enter submits the goal, Open Settings has the focus ring, and Tab reaches Not now.
- [ ] With VoiceOver on, the Permission sentence is read when it appears and again when it changes.
- [ ] The README's reset command resets Next Step and leaves other apps' Accessibility permission alone.

## Code review checklist

- [ ] `accessibility_granted` never prompts. Only `open_accessibility_settings` makes the official request.
- [ ] `open_accessibility_settings` takes no input, and the URL is a constant.
- [ ] Both commands are declared in `build.rs` and allowed only for the strip.
- [ ] Every `unsafe` block has a `// SAFETY:` comment, and the macOS code is under `cfg(target_os = "macos")`.
- [ ] The once-a-second check runs only while the Permission state is showing.
- [ ] The wording matches `specs/design.md`, and only theme tokens are used for styling.
- [ ] The temporary spike code is gone.
- [ ] `specs/design.md` and the README are updated, and phase 4 is ticked in `specs/roadmap.md`.
- [ ] Nothing out of scope was added: no tree reading, Screen Recording, onboarding, signing certificate or window resizing.
