# Plan: Accessibility permission

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-4-accessibility-permission` and the working tree is clean.
2. Run `npm run check` to confirm the starting point is green.
3. Check for other copies of Next Step with the same identifier, such as `/Applications/Next Step.app`. They can confuse the Accessibility list, so ask the user before removing any.

## 2. Native check and spike

1. Add `objc2-core-foundation` (already in `Cargo.lock`) to the macOS-only dependencies in `src-tauri/Cargo.toml`, with only the features needed.
2. Create `src-tauri/src/permission.rs` with the `AXIsProcessTrustedWithOptions` and `kAXTrustedCheckOptionPrompt` declarations, a check that doesn't prompt, a request that does, and a function that opens the pane. Give every `unsafe` block a `// SAFETY:` comment.
3. Call them temporarily from `setup`, logging the check once a second. Run `npm run tauri build` and open the built app by its path with `open`, so that macOS ties the permission to Next Step and not to the terminal.
4. Answer the four spike questions. The user turns the switch on and off.
5. Fill in "Spike result" in `requirements.md`, and remove the temporary code. If question 1 or 3 is "no", stop and tell the user.

## 3. Commands

1. Turn the functions into the `accessibility_granted` and `open_accessibility_settings` commands, with non-macOS versions, and register them in `lib.rs`.
2. Declare both commands in `src-tauri/build.rs` with `tauri_build::AppManifest`, and add `allow-accessibility-granted` and `allow-open-accessibility-settings` to `capabilities/default.json`.
3. Rust tests: the URL points at the Accessibility pane, and the `default` capability is still only for the strip and has exactly the expected permissions.

## 4. Permission state

1. Add `src/strip/permission.ts`, wrapping the two commands so tests can mock them, like `window.ts`.
2. Add `src/strip/PermissionState.tsx` with the three sentences, Not now and Open Settings, using the existing button styles and theme tokens.
3. Check once a second while it's mounted, and never start a check while one is still running. Clear the timer and ignore late answers after it unmounts.

## 5. Flow

1. In `Strip.tsx`, replace the single `goal` state with the three states: Ask, Permission and Working, the last two with the goal.
2. On Start, check the permission, then show Working or Permission. Keep Ask on screen during the check, and ignore a second Start until it's finished.
3. Once granted, go from Permission to Working with the same goal. Not now goes to Ask.

## 6. Frontend tests

1. Update the existing tests in `Strip.test.tsx` to mock the permission as granted. Their expectations stay the same.
2. Not granted: Start shows the Permission sentence and both buttons, with Open Settings focused.
3. Open Settings calls the command once and changes the sentence. If the command fails, the fallback sentence shows.
4. With fake timers: once the check returns `true`, the strip shows "Working out the steps" with the typed goal.
5. Not now returns to an empty, focused goal box, and no more checks run.
6. A failed check shows Permission.
7. axe finds no violations in the Permission state, before and after Open Settings.

## 7. Housekeeping

1. `specs/design.md`: add the "after Open Settings" and fallback sentences to state 2, change "first run only" and "First run, if…" to "whenever the permission is missing", and add a phase 4 paragraph to "Relation to other specs".
2. `README.md`: replace the Accessibility reset with `tccutil reset Accessibility com.nextstep.desktop`, and explain that permission checks should be done on the built app.
3. Tick phase 4 in `specs/roadmap.md`.
4. Run `npm run format` and `npm run format:rust`, then `npm run check`.
5. Run the `changelog` skill before merging.
