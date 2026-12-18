# Roadmap

The order to build Next Step in, as very small phases. Each phase should be a single short branch with its own spec under `specs/`. Tick a phase off when its branch is merged. Phases are built in order unless a spec says otherwise.

## Prototype: the guided loop on macOS

Goal: a non-technical person changes their desktop wallpaper using only Next Step.

- [x] **1. Project scaffold.** Set up a Tauri 2 + React + TypeScript app that opens a window, with lint, format and test commands for both TypeScript and Rust. Ignore `.env` in git.
- [x] **2. Floating strip.** A small, see-through, always-on-top strip at the top centre of the screen, with a text box for the user's goal. It has no behaviour yet. See `specs/design.md`.
- [x] **3. Click-through overlay.** A full-screen, transparent, click-through window that draws a test highlight at fixed coordinates, without blocking clicks underneath.
- [x] **3b. Show over full-screen apps.** Make the strip and the overlay appear on another app's full-screen Space, probably by turning both into non-activating macOS panels. Start with a short spike, since simpler window settings didn't work in phase 2.
- [x] **4. Accessibility permission.** Detect whether the Accessibility permission is granted. If it isn't, explain why it's needed in plain language and open the right System Settings pane.
- [x] **5. Read the accessibility tree.** Read the frontmost window's accessibility tree from Rust and reduce it to role, label and frame for each element. Show it in a dev-only view. Clicking the strip makes Next Step the active app, so remember the last app that wasn't Next Step and read that one.
- [x] **5b. Read the menu bar and the Dock.** Read the front app's menu bar, any open menu, and the Dock, in the same form as phase 5. Many tasks start there, such as opening System Settings to change the wallpaper, so it's needed before planning in phase 7.
- [ ] **5c. Read the menu bar panels.** Read the panels that open from Apple's icons on the right of the menu bar, such as the Wi-Fi list. They are windows of Control Center, not menus of the front app, so phase 5b only lists the icons.
- [ ] **6. Basic privacy guard.** Drop the values of secure (password) fields from the tree. Add an always-visible "watching" indicator and a Pause button that stops all capture.
- [ ] **7. Plan a task.** Send the goal and the reduced tree to Claude Sonnet 5.5, using the local dev key, and get back a structured plan: steps, each with an instruction, a target element and a success condition.
- [ ] **8. Show a step.** Show the current step's instruction in the strip.
- [ ] **9. Highlight the target.** Map the target element's frame to overlay coordinates, accounting for display scaling and multiple monitors, and highlight it.
- [ ] **10. Watch for changes.** Listen for UI changes such as focus, window and value changes, and wait about 1 second for the screen to settle before re-reading.
- [ ] **11. Verify and advance.** Check the step's success condition against the new tree. On success, move on to the next step.
- [ ] **12. Recover from mistakes.** If the user takes a wrong turn, explain how to get back on track. If nothing changes for a while, give a gentle reminder.
- [ ] **13. Prototype milestone.** Walk a non-technical tester through changing the wallpaper, with no outside help. Fix whatever blocks them. Watch for people using ⌘-Tab or relaunching Next Step from a full-screen app, which moves them to the desktop.

## Precision: when the tree isn't enough

- [ ] **14. Screenshot fallback.** Capture only the active window, and only when the tree lacks the target. Black out password fields using their accessibility frames before sending.
- [ ] **15. Frame diffing.** Skip the model call when the screen hasn't meaningfully changed.
- [ ] **16. Local history and settings.** Store task history and settings in SQLite, never screenshots.

## Privacy: full on-device redaction

- [ ] **17. PII redaction.** Find text with Apple Vision OCR, then detect and blur card numbers, emails, phone numbers, IDs, addresses and one-time codes before anything is sent.
- [ ] **18. Sensitive-app blocklist.** Pause capture automatically in password managers, banking apps and login pages.
- [ ] **19. Privacy test suite.** Add fixture screenshots and trees with known sensitive data, and tests that prove none of it leaves the device.

## Backend proxy

- [ ] **20. Cloudflare Worker proxy.** Add a stateless proxy that holds the API key and stores nothing. Switch the app to call it, and remove the dev key path from release builds.
- [ ] **21. Usage limits.** Enforce daily limits on the proxy using an anonymous per-install token, with no accounts.
- [ ] **22. Bring your own key.** Add an optional setting that calls the API directly with the user's own key, stored in the macOS Keychain.

## Accessibility and languages

- [ ] **23. Read instructions aloud.** Read each step aloud with the built-in macOS speech, with an on/off setting.
- [ ] **24. Spoken goals.** Let the user say their goal instead of typing it.
- [ ] **25. Internationalization.** Move all UI strings into an i18n framework, and have the model reply in the user's language.
- [ ] **26. Persian and RTL.** Add a Persian translation and a right-to-left strip layout.

## macOS release

- [ ] **27. First-run onboarding.** Walk the user through granting the Screen Recording and Accessibility permissions, and explain what Next Step can and can't see.
- [ ] **28. More tasks.** Test and fix a small set of common tasks beyond the wallpaper, such as connecting to Wi-Fi, attaching a photo to an email and installing an app.
- [ ] **29. Signed build.** Produce a notarized macOS build, published on GitHub Releases.

## Later

These are kept coarse on purpose. Break each into small phases when it's next.

- [ ] **Windows.** UI Automation, Windows OCR, and a signed installer.
- [ ] **Android.** AccessibilityService, MediaProjection and an overlay permission, distributed as an APK and on F-Droid.
- [ ] **Local model.** An optional Ollama mode for maximum privacy.
