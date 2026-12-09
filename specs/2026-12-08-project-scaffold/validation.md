# Validation: Project scaffold

This feature can be merged into `main` once every item below is true.

## Automated checks (each must exit 0)

- [ ] `npm ci`
- [ ] `npm run build`
- [ ] `npm run typecheck`
- [ ] `npm run lint`
- [ ] `npm run format:check`
- [ ] `npm test`
- [ ] `npm run format:rust:check`
- [ ] `npm run lint:rust` (clippy with `-D warnings`)
- [ ] `npm run test:rust`
- [ ] `npm run check` runs all of the above in one command.
- [ ] The GitHub Actions CI workflow passes on the branch's pull request.

## Sanity checks

- [ ] Change the heading text in `App.tsx`: `npm test` fails. Revert it, and the test passes again.
- [ ] Add an unused variable to `App.tsx`: `npm run lint` fails. Revert it.
- [ ] Add `let x = 1;` (unused) to `lib.rs`: `npm run lint:rust` fails. Revert it.
- [ ] Mis-indent a line in a `.ts` file and in a `.rs` file: `format:check` and `format:rust:check` fail. Revert both.
- [ ] Create a `.env` file: it does not appear in `git status`. Delete it.

## Manual checks

- [ ] `npm run tauri dev` opens one window titled "Next Step" that shows the "Next Step" heading, with no console errors.
- [ ] `npm run tauri build` finishes and produces `src-tauri/target/release/bundle/macos/Next Step.app`.
- [ ] Opening that `.app` shows the same window. An unsigned-app warning from macOS is expected.

## Code review checklist

- [ ] No template demo code is left: no `greet` command, no template logos, no demo CSS.
- [ ] `tauri.conf.json` has the title "Next Step", the identifier `com.nextstep.desktop`, and no capability permissions beyond the defaults the window needs.
- [ ] `tsconfig.json` has `strict: true`.
- [ ] `.nvmrc` and `rust-toolchain.toml` are present, and CI uses both.
- [ ] `.gitignore` covers `node_modules/`, `dist/`, `src-tauri/target/`, `.env`, `.env.*` and `.DS_Store`.
- [ ] No build output, `node_modules` or secrets are committed.
- [ ] The README "Getting started" commands match the real scripts.
- [ ] Phase 1 is ticked in `specs/roadmap.md`.
- [ ] Nothing out of scope was added: no panel or overlay behaviour, no permission or capture code, no API code.
