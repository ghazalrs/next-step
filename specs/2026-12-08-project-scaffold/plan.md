# Plan: Project scaffold

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-1-project-scaffold`. The only expected change is the untracked, empty `.gitignore`.
2. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`. Then open a new shell and confirm that `rustc -V` and `cargo -V` work.
3. Confirm `xcode-select -p` prints a path and `node -v` is v24.

## 2. Generate the app

1. Run `npm create tauri-app@latest` in a temporary folder (name `next-step`, identifier `com.nextstep.desktop`, frontend TypeScript, npm, React, TypeScript).
2. Move the generated files into the repo root without overwriting `README.MD`, `specs/` or `.claude/`.
3. Run `npm install`, then `npm run tauri dev`, and confirm the template window opens.

## 3. Trim the template

1. Remove the `greet` command from `src-tauri/src/lib.rs` and the matching `invoke` call from `src/App.tsx`.
2. Remove the template logos, demo assets and demo CSS.
3. Replace `App.tsx` with a placeholder `<h1>Next Step</h1>`.
4. In `src-tauri/tauri.conf.json`, set the window title to "Next Step" and confirm `productName` and `identifier`.
5. Remove any capability permissions that only the demo needed.

## 4. Version files and gitignore

1. Add `.nvmrc` containing `24`.
2. Add `rust-toolchain.toml` with channel `stable` and components `clippy` and `rustfmt`.
3. Fill in `.gitignore`: `node_modules/`, `dist/`, `src-tauri/target/`, `.env`, `.env.*`, `.DS_Store`. Merge in anything the template added.

## 5. TypeScript tooling

1. Turn on `strict` in `tsconfig.json`, if the template hasn't already.
2. Add ESLint with a flat config: `@eslint/js`, `typescript-eslint` and `eslint-plugin-react-hooks`. Ignore `dist/` and `src-tauri/`.
3. Add Prettier with a `.prettierignore` covering build output, `src-tauri/target/` and `package-lock.json`.
4. Add Vitest with a `jsdom` environment and `@testing-library/react`.
5. Add npm scripts: `lint`, `format`, `format:check`, `typecheck`.

## 6. Rust tooling

1. Run `cargo fmt` on `src-tauri/`.
2. Fix any `cargo clippy --all-targets -- -D warnings` findings.
3. Add npm scripts: `lint:rust`, `format:rust`, `format:rust:check`, `test:rust` (each one using `--manifest-path src-tauri/Cargo.toml`).

## 7. Tests

1. Add `src/App.test.tsx`: render `<App />` and assert the "Next Step" heading is shown.
2. Add a Rust unit test in `src-tauri/src/lib.rs`, for example one that checks the app builder can be created without running it. If nothing in the crate is meaningful to test yet, add a test-module skeleton with one trivial assertion.
3. Add the `test` script (`vitest run`) and the aggregate `check` script, which runs `build`, `typecheck`, `lint`, `format:check`, `test`, `format:rust:check`, `lint:rust` and `test:rust` in that order. `build` comes first because Tauri's Rust build needs the frontend `dist/` folder to exist.

## 8. CI

1. Add `.github/workflows/ci.yml`, triggered on pushes to `main` and on pull requests, and running on `macos-latest`.
2. Steps: checkout, `actions/setup-node` with `node-version-file: .nvmrc` and the npm cache, the Rust toolchain from `rust-toolchain.toml`, a cargo cache (`Swatinem/rust-cache` with `workspaces: src-tauri`), `npm ci`, then `npm run check`.
3. Push the branch and confirm the workflow passes.

## 9. Housekeeping

1. Run `npm run format` once, so the existing Markdown matches Prettier.
2. Update the README "Getting started" section with the prerequisites, `npm install`, `npm run tauri dev`, `npm run check` and `npm run tauri build`.
3. Tick phase 1 in `specs/roadmap.md`.
4. Run the `changelog` skill before merging.
