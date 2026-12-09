# Requirements: Project scaffold

Branch: `phase-1-project-scaffold`
Roadmap item: **1. Project scaffold.** Set up a Tauri 2 + React + TypeScript app that opens a window, with lint, format and test commands for both TypeScript and Rust. Ignore `.env` in git.

## Context

The repo has documentation only so far (`README.MD`, `specs/`, `.claude/skills/`), and `.gitignore` is empty. The development machine has Node 24 and Xcode, but **no Rust toolchain**.

`specs/tech-stack.md` fixes the stack: Tauri 2 (Rust), React + TypeScript, npm, ESLint + Prettier, Vitest, `cargo clippy` + `cargo fmt`, `cargo test`. Every later phase builds on this scaffold. The panel (phase 2) and overlay (phase 3) will be windows of this app, and the accessibility-tree code (phase 5) will live in its Rust crate. So the scaffold needs to be clean and free of demo code, and its checks should be easy to run.

Phase 7 adds a local API key in `.env`. This phase makes sure git ignores `.env` before that file can exist.

## In scope

- Install Rust with rustup on the development machine. This is a setup step, not a repo change, beyond a `rust-toolchain.toml`.
- A Tauri 2 app at the repo root (`src/` for React, `src-tauri/` for Rust), generated with `create-tauri-app` from its React + TypeScript template.
- All template demo code removed: the `greet` command, the logos and the demo styles.
- A single window titled "Next Step" that shows a plain placeholder heading.
- TypeScript tooling: strict `tsconfig`, ESLint (flat config with the TypeScript and React Hooks rules), Prettier, Vitest with one smoke test that renders the app.
- Rust tooling: `cargo fmt`, `cargo clippy` with warnings treated as errors, and one unit test.
- npm scripts for every check, plus one `check` script that runs them all (listed in `validation.md`).
- A `.gitignore` covering `node_modules/`, `dist/`, `src-tauri/target/`, `.env`, `.env.*` and `.DS_Store`.
- Version files: `.nvmrc` (Node 24) and `rust-toolchain.toml` (stable, with clippy and rustfmt).
- GitHub Actions CI on a macOS runner that runs `npm run check` on pushes to `main` and on pull requests.
- README "Getting started" updated with the real setup and dev commands.

## Out of scope

- The floating panel and always-on-top behaviour (phase 2).
- The transparent click-through overlay (phase 3).
- macOS permission checks (phase 4) and any accessibility or capture code (phases 5 and 14).
- Any model or API code, and an `.env.example` (phase 7).
- Running `tauri build` in CI, plus code signing and notarization (phase 29).
- Pre-commit hooks.
- The Cloudflare Worker proxy (phase 20).

## Decisions

| Decision       | Choice                                                                             | Reason                                                                                                                                               |
| -------------- | ---------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| Scaffolding    | `npm create tauri-app` (React + TS template), then trim                            | Gives the current official config. Trimming is less work and less config drift than setting it up by hand.                                           |
| Repo layout    | Tauri app at the repo root; the proxy will get its own `proxy/` folder in phase 20 | The standard Tauri layout and the simplest option now. No workspace tooling is needed for one app.                                                   |
| Rust install   | rustup, stable channel, pinned in `rust-toolchain.toml`                            | The method Tauri recommends. The toolchain file keeps local and CI versions the same.                                                                |
| Node version   | Node 24, in `.nvmrc`                                                               | Matches the dev machine. CI reads the same file.                                                                                                     |
| App identifier | `com.nextstep.desktop`                                                             | Tauri requires a reverse-domain ID, and macOS ties permissions to it, so it should be stable from the start. It can still be changed before phase 4. |
| Window         | One window, title "Next Step", placeholder heading only                            | Phase 2 turns it into the panel, so it gets no styling work now.                                                                                     |
| Prettier scope | The whole repo, including Markdown                                                 | One consistent format. The existing docs are reformatted once in this branch.                                                                        |
| Clippy         | `-D warnings`                                                                      | A clean baseline is cheapest to keep from day one.                                                                                                   |
| CI             | GitHub Actions on `macos-latest`, running `npm run check`                          | macOS is the only target, and the checks protect every later phase.                                                                                  |
| Release build  | Checked by hand in this phase, not in CI                                           | Proves the bundle works without adding a slow CI job.                                                                                                |
