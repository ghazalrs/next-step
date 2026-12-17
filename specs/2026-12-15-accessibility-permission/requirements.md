# Requirements: Accessibility permission

Branch: `phase-4-accessibility-permission`
Roadmap item: **4. Accessibility permission.** Detect whether the Accessibility permission is granted. If it isn't, explain why it's needed in plain language and open the right System Settings pane.

## Context

From phase 5 on, Next Step reads other apps' accessibility trees, which macOS only allows once the user turns on Next Step under System Settings → Privacy & Security → Accessibility. Only the user can turn it on. This phase adds the check and the strip's **Permission** state (state 2 in `specs/design.md`).

Today `src/strip/Strip.tsx` goes straight from Ask to the placeholder "Working out the steps" state when the user presses Start. `src-tauri/src/lib.rs` has no Tauri commands yet, and the `default` capability covers the strip only.

How macOS behaves:

- `AXIsProcessTrustedWithOptions` returns whether the app has the permission. With the `kAXTrustedCheckOptionPrompt` option it also makes the official request: Apple's pop-up may show, and the app should be added to the Accessibility list, switched off. Developers report that this varies between macOS versions, so it's tested first (see "Spike").
- The Accessibility pane opens with the URL `x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility`.
- The permission is tied to the app's signature. Our builds are ad-hoc signed, so a rebuild can lose it, sometimes with the switch still showing as on.
- With `npm run tauri dev`, the permission belongs to the app that launched it (Terminal or VS Code), not to Next Step. This phase is therefore checked on the built app.

The window stays 630×60. The Permission sentence is about 574 px wide at 16 px, and about 335 px is left beside the two buttons, so it wraps to two lines (about 45 px), which fits.

## In scope

- **Spike first**, on the built app, with the result written under "Spike result" below before the strip's state is built. It answers:
  1. Does the request add Next Step to the Accessibility list?
  2. Does Apple's pop-up show, and does it get in the way when the pane opens at the same time?
  3. Does the check notice the switch being turned on, and off again, without restarting the app?
  4. Does `tccutil reset Accessibility com.nextstep.desktop` reset only Next Step?

  If 1 or 3 is "no", stop and agree a new approach with the user.

- **Native code:** a new `src-tauri/src/permission.rs` with two Tauri commands, used by the strip only:
  - `accessibility_granted() -> bool`: checks without prompting.
  - `open_accessibility_settings() -> Result<(), String>`: makes the official request, then opens the Accessibility pane with `/usr/bin/open` and the fixed URL above. It takes no input from the page.
- **Least privilege:** both commands are declared in `src-tauri/build.rs` and allowed only in the strip's `default` capability, so the overlay can't call them.
- **When it's checked:** on every Start, not only on the first run. If granted, the strip goes straight to "Working out the steps". If not, or if the check fails, it shows Permission.
- **Permission state:** a new `src/strip/PermissionState.tsx`, with no leading mark:

  | Moment               | Sentence                                                                           | Buttons                          |
  | -------------------- | ---------------------------------------------------------------------------------- | -------------------------------- |
  | Before Open Settings | "Next Step needs to see your screen to point things out. It never clicks for you." | Not now, Open Settings (primary) |
  | After Open Settings  | "Turn on Next Step in the list. Your Mac may ask for your password."               | Not now, Open Settings (primary) |
  | Settings didn't open | "Open System Settings, then Privacy & Security, then Accessibility."               | Not now, Open Settings (primary) |

- **Continuing automatically:** while Permission is showing, the strip checks once a second. Once granted, it moves on to "Working out the steps" with the goal already typed. The checking stops as soon as the state is left.
- **Not now** returns to an empty Ask state, as Cancel does.
- **Accessibility:** the sentence has `role="status"`, so VoiceOver reads it when it changes. Open Settings is focused when the state appears, and keeps focus when the sentence changes.
- **Non-macOS builds** still compile: there, `accessibility_granted` returns `true` and `open_accessibility_settings` does nothing.
- **Tests:** Vitest tests for the new state and flow, and Rust tests for the settings URL and the capability.
- **Docs:** `specs/design.md` and the README's permissions section.

## Out of scope

- Reading the accessibility tree (phase 5).
- The Screen Recording permission (phase 14, and onboarding in phase 27).
- A full first-run walkthrough (phase 27).
- Noticing the permission being turned off after a task has started. The next Start catches it.
- Highlighting the switch in System Settings. The overlay can't find it without the permission.
- A signing certificate (phase 29, or earlier if resetting becomes a nuisance).
- Windows and Android permissions.

## Spike result

Run on 2026-12-15 on macOS 26.5.2, on the built app, after a reset. The user turned the switch on and off.

1. **The request adds Next Step to the list: yes.** It appeared under Privacy & Security → Accessibility, switched off.
2. **Apple's pop-up shows, and System Settings opens too.** The pop-up was listed in the middle of the screen, over the left part of the System Settings window. It didn't overlap the switches. It sits at the normal window level, below the strip.
3. **The check notices changes without a restart: yes**, both on and off. It was checked once a second.
4. **`tccutil reset Accessibility com.nextstep.desktop` resets only Next Step: yes.** Other apps in the list stayed on.

So the approach is kept as planned.

## Decisions

| Decision           | Choice                                                                         | Reason                                                                                                  |
| ------------------ | ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------- |
| Opening Settings   | Make the official request, then open the Accessibility pane                    | Next Step should then be in the list, so the user only turns on one switch. Chosen by the user.         |
| While waiting      | The sentence changes to say what to turn on                                    | A non-technical user needs help finding the switch. Chosen by the user.                                 |
| Once granted       | Check once a second and continue with the typed goal                           | No extra step for the user. Chosen by the user.                                                         |
| Dev builds         | Document a reset for Next Step only, no certificate                            | Nothing to set up, and other apps keep their permission. Chosen by the user.                            |
| When to ask        | After Start, whenever the permission is missing                                | Matches the flow in `specs/design.md`, and also covers the permission being turned off later.           |
| Not now            | Back to an empty Ask state                                                     | Matches `specs/design.md` and Cancel.                                                                   |
| Wording colour     | Plain white, no amber                                                          | Amber marks a target the overlay is outlining, and there is no outline here.                            |
| If the check fails | Treat as not granted                                                           | The user gets a way forward instead of a later failure.                                                 |
| Native code        | Own code calling the system function, using `objc2-core-foundation`, no plugin | It's already in `Cargo.lock` through Tauri, so no package is added. Same approach as phase 3b.          |
| Opening the URL    | `/usr/bin/open` with a fixed URL, from Rust                                    | No opener plugin, and the page can't choose what gets opened.                                           |
| Window size        | Unchanged, 630×60                                                              | The sentences fit on two lines. Fitting the window to its content comes with the Step states (phase 8). |
