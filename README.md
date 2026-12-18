# Next Step

**An AI companion that watches your screen and walks you through any tech task, one step at a time.**

Next Step is for people who aren't comfortable with technology. Instead of reading a long list of instructions, users tell Next Step what they want to do, such as "install Zoom", "attach a photo to an email" or "change my Wi-Fi password". A small, see-through strip at the top of the screen then guides them through the task one step at a time. It points at exactly where to click, watches what the user does, confirms when each step works, and helps them recover when something goes wrong.

---

## How it works

1. **The user states a goal** by typing or speaking it into the floating Next Step strip.
2. **Next Step looks at the screen.** It reads the OS accessibility tree and, when needed, takes a redacted screenshot of the active window.
3. **The AI plans the task** and breaks it into small steps. Each step has a target element and a success condition.
4. **Next Step shows the next step.** A highlight or arrow appears over the right button, with a short instruction (optionally read aloud).
5. **The user acts, and Next Step checks the result.** When the screen changes, Next Step checks whether the step succeeded:
   - Success: move on to the next step
   - Wrong turn: explain how to get back on track
   - No change: give a gentle reminder

---

## Key features

- **Floating transparent overlay.** It stays on top of other windows and never blocks clicks underneath.
- **Visual pointing.** It highlights the exact button or field to use next.
- **Live feedback loop.** It reacts to clicks, form input and window changes.
- **Mistake recovery.** It notices when the user goes off track and helps them get back.
- **Privacy first.** Sensitive data is redacted on the device before anything leaves it.
- **Voice support.** Instructions can be read aloud for users who struggle with text.
- **Multilingual.** This includes right-to-left languages such as Persian.

---

## Architecture

```
┌──────────────── User device (Next Step app) ───────────────┐
│                                                            │
│  Overlay UI      → highlight on next target + instructions │
│       ▲                                                    │
│  Task Engine     → goal → plan → step → wait → verify →    │
│                    next step / correction                  │
│       ▲                                                    │
│  Privacy Filter  → redact passwords & PII, pause on        │
│                    sensitive apps                          │
│       ▲                                                    │
│  Capture Layer   → accessibility tree + screenshot +       │
│                    UI event listener                       │
│                                                            │
│  SQLite (local)  → task history & settings (no screenshots)│
└───────────────────────────┬────────────────────────────────┘
                            │ HTTPS (sanitized data only)
                 ┌──────────▼──────────┐
                 │  Backend proxy      │  holds API key, rate-limits,
                 │  (stateless)        │  stores nothing
                 └──────────┬──────────┘
                            ▼
                    Vision LLM API
```

### Components

| Component          | Responsibility                                                                                                                                                                                                                |
| ------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Capture Layer**  | Reads the accessibility tree (UI Automation on Windows, AX API on macOS, AccessibilityService on Android), captures the active window, and listens for clicks and window changes. It never records the content of keystrokes. |
| **Privacy Filter** | Masks password fields, detects and blurs PII with on-device OCR and pattern matching, and pauses capture entirely in blocklisted apps.                                                                                        |
| **Task Engine**    | A state machine that tracks the plan, the current step and its success condition. It decides when to call the model.                                                                                                          |
| **Overlay UI**     | A transparent, always-on-top window with click-through, so it can draw highlights and show instructions without getting in the way.                                                                                           |
| **Backend proxy**  | A stateless serverless function that keeps the API key off the device and enforces usage limits.                                                                                                                              |

### Efficiency

- **Debouncing:** Next Step waits about 1 second after a UI change before capturing, so the screen has time to settle.
- **Frame diffing:** If the screen hasn't meaningfully changed, nothing is sent to the model.
- **Accessibility tree first:** Structured text is cheaper and more precise than images. Screenshots are only a fallback.

---

## Tech stack

| Layer                | Technology                                                         |
| -------------------- | ------------------------------------------------------------------ |
| Desktop shell        | [Tauri](https://tauri.app/) (Rust)                                 |
| UI                   | TypeScript + React or Svelte                                       |
| Screen capture       | `xcap` (Rust) + OS accessibility APIs                              |
| Android (planned)    | Kotlin (MediaProjection, AccessibilityService, overlay permission) |
| Backend              | TypeScript on Cloudflare Workers or Supabase Edge Functions        |
| AI                   | Vision-capable LLM via API; optional local model via Ollama        |
| UI element detection | OS accessibility APIs; Microsoft OmniParser as a fallback          |
| On-device OCR        | Windows OCR, Apple Vision, or Tesseract                            |
| PII detection        | Microsoft Presidio or custom patterns                              |
| Local storage        | SQLite                                                             |
| Text-to-speech       | Built-in OS TTS                                                    |

---

## Privacy

Privacy is a core requirement. All of the following happens **on the user's device, before any data is sent**:

1. **Password fields are masked.** They are identified through the accessibility tree (secure fields) and blacked out.
2. **PII is redacted.** Card numbers, emails, phone numbers, government IDs, addresses and one-time codes are detected with local OCR and blurred.
3. **Sensitive apps are blocklisted.** In password managers, banking apps and login pages, capture stops entirely.
4. **Only the active window is captured.** Notifications, other windows and other tabs are never included.
5. **Nothing is stored.** Screenshots live in memory only and are discarded after use. The backend is stateless. AI providers are used under zero-data-retention or no-training terms.
6. **The user stays in control.** An always-visible indicator shows when Next Step is watching, and a large **Pause** button is always available.
7. **No secrets ship in the client.** API keys live only on the backend proxy.

---

## Platform support

| Platform  | Status        | Notes                                                                                                           |
| --------- | ------------- | --------------------------------------------------------------------------------------------------------------- |
| macOS     | First target  | Developed and tested locally; requires Screen Recording and Accessibility permissions                           |
| Windows   | Planned       | Full capture and overlay support                                                                                |
| Android   | Planned       | Distributed as an APK / F-Droid                                                                                 |
| Web (PWA) | Demo only     | Limited to `getDisplayMedia` with a prompt every session; Document Picture-in-Picture works only in Chrome/Edge |
| iOS       | Not supported | iOS doesn't allow apps to see other apps or draw overlays on top of them                                        |

---

## Distribution

> Next Step is not distributed yet. It is currently built and run locally for development and testing. The plan below applies once it's ready for other users.

Next Step will be **free** and distributed outside paid app stores:

- **Desktop:** installers published on GitHub Releases
  - Windows builds are signed through [SignPath](https://signpath.io/) (free for open source) or Azure Trusted Signing to avoid SmartScreen warnings
  - macOS builds need Apple Developer notarization for a smooth install experience
- **Android:** APK download and/or F-Droid

### AI costs

The app is free to use. Model costs are kept under control with:

- Daily usage limits per user
- Frame diffing and accessibility-first capture
- An optional **bring-your-own API key** mode
- An optional **local model** mode for maximum privacy

---

## Roadmap

- [ ] **Phase 1 – Prototype:** macOS only, one simple task, working see → instruct → wait → verify loop
- [ ] **Phase 2 – Precision:** accessibility-tree integration and an overlay that highlights the target element
- [ ] **Phase 3 – Privacy:** full on-device redaction pipeline, app blocklist, thorough testing
- [ ] **Phase 4 – Accessibility:** voice guidance, Persian/RTL and multilingual support
- [ ] **Phase 5 – More platforms:** Windows build, then Android
- [ ] **Phase 6 – Release:** signed builds and public distribution

---

## Getting started

> Next Step is in early development. The app currently opens an empty window; the guided loop is being built phase by phase (see [`specs/roadmap.md`](specs/roadmap.md)).

### Prerequisites (macOS)

- Xcode Command Line Tools (`xcode-select --install`)
- [Rust](https://www.rust-lang.org/tools/install) via rustup. The repo's `rust-toolchain.toml` selects the stable toolchain with clippy and rustfmt.
- [Node.js](https://nodejs.org/) 24 (see `.nvmrc`)

### Run it

```bash
npm install
npm run tauri dev
```

This also opens the **inspector**, a developer's window that isn't in release builds. Use another app, then press **Refresh** to list what Next Step reads: the app's menus and front window, Apple's menu bar icons and the Dock. To include an open menu, press **Refresh in 3 seconds** and open the menu before it reads. It needs the Accessibility permission (see below). What people type in text fields is never read.

### Checks

```bash
npm run check   # build, type-check, lint, format check and tests, for both TypeScript and Rust
npm run format  # format TypeScript and Markdown with Prettier
npm run format:rust
```

CI runs `npm run check` on every pull request.

### Release build

```bash
npm run tauri build
```

This produces an unsigned app at `src-tauri/target/release/bundle/macos/Next Step.app`.

### macOS permissions

Grant these in **System Settings → Privacy & Security**:

- **Screen Recording**, for screen capture
- **Accessibility**, for reading the UI tree

With `npm run tauri dev`, macOS ties these permissions to the app that launched Next Step (Terminal, iTerm or VS Code), not to Next Step itself. To test the permission screens, build the app and open it from Finder instead.

Unsigned builds can lose these permissions after a rebuild, sometimes with the switch still showing as on. If that happens, reset them for Next Step only:

```bash
tccutil reset ScreenCapture com.nextstep.desktop
tccutil reset Accessibility com.nextstep.desktop
```

Then grant the permissions again.

---

## Contributing

Contributions, ideas and feedback are welcome. Please open an issue to discuss what you'd like to change before submitting a pull request.

---

## License

To be decided.
