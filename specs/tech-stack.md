# Tech stack

The technologies Next Step is built with, and why. Use the latest stable version of each one when a phase introduces it, and record the exact version in the project's manifests (`package.json`, `Cargo.toml`) rather than here.

## Desktop app

| Layer                      | Choice                                                                       | Why                                                                                                                |
| -------------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| App shell                  | Tauri 2 (Rust)                                                               | Small native binaries and direct access to OS APIs from Rust. Supports transparent, always-on-top windows.         |
| Strip and overlay UI       | TypeScript + React                                                           | The largest ecosystem and the most Tauri examples. Mature i18n and RTL libraries for later phases.                 |
| Styling                    | Tailwind CSS v4 (`@tailwindcss/vite`), with theme tokens in `src/styles.css` | Consistent spacing and type scales, built-in dark mode and right-to-left utilities.                                |
| Accessibility tree (macOS) | AX API, called from Rust                                                     | The main source of screen information. It is structured, precise and cheap, and it marks secure (password) fields. |
| Screen capture             | `xcap` (Rust)                                                                | Captures only the active window. Used as a fallback when the accessibility tree isn't enough.                      |
| On-device OCR              | Apple Vision framework                                                       | Built into macOS and runs locally. Finds text to redact in screenshots.                                            |
| PII detection              | Custom patterns, with Microsoft Presidio as an option                        | Card numbers, emails, phone numbers, government IDs, addresses and one-time codes.                                 |
| Local storage              | SQLite                                                                       | Task history and settings only. Never screenshots.                                                                 |
| Text-to-speech             | Built-in macOS speech                                                        | Free, offline, and supports multiple languages.                                                                    |

## AI

| Layer            | Choice                                                        | Why                                                                                                                         |
| ---------------- | ------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Model            | Claude Sonnet 5.5 (`claude-sonnet-5-5`) via the Anthropic API | Strong at vision and understanding screens, with the latency and cost a per-step loop needs.                                |
| Prototype access | API key in a local `.env` file, never committed               | The fastest path to a working loop on the developer's machine. It is replaced by the proxy before anyone else runs the app. |
| Later options    | Bring-your-own API key; local model via Ollama                | For heavy users and for maximum privacy.                                                                                    |

## Backend

| Layer | Choice                           | Why                                                                                                               |
| ----- | -------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Proxy | TypeScript on Cloudflare Workers | Stateless, with no database. Keeps the API key off devices, has built-in rate limiting, and a generous free tier. |

The proxy forwards sanitized requests to the model and stores nothing: no request bodies, no logs of content.

## Tooling

| Purpose                    | Choice                       |
| -------------------------- | ---------------------------- |
| Package manager            | npm                          |
| TypeScript lint and format | ESLint + Prettier            |
| TypeScript tests           | Vitest + Testing Library     |
| Accessibility checks       | `axe-core` in Vitest         |
| Rust lint and format       | `cargo clippy` + `cargo fmt` |
| Rust tests                 | `cargo test`                 |

## Platforms

| Platform | Status                                                |
| -------- | ----------------------------------------------------- |
| macOS    | First target; all early phases                        |
| Windows  | Later (UI Automation, Windows OCR)                    |
| Android  | Later (Kotlin, AccessibilityService, MediaProjection) |
| iOS      | Not supported                                         |

## Constraints

- No secrets ship in the client once the proxy exists. Until then, the dev key lives only in a git-ignored `.env`.
- Nothing is sent to the model without first passing the on-device privacy guard.
- The AI provider is used under zero-data-retention or no-training terms.
