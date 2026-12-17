# Plan: Read the accessibility tree

See `requirements.md` for scope and decisions, and `validation.md` for the criteria to merge.

## 1. Prepare

1. Confirm the current branch is `phase-5-accessibility-tree` and the working tree is clean.
2. Run `npm run check` to confirm the starting point is green.
3. Add the `objc2` features and crates needed to the macOS-only dependencies in `src-tauri/Cargo.toml` (`NSWorkspace` and `NSRunningApplication` in `objc2-app-kit`, plus `objc2-foundation` and `block2`). Check that `Cargo.lock` gains no new packages.

## 2. Reducing (no system calls)

1. Create `src-tauri/src/screen/` with the `ScreenTree`, `Element` and `Frame` types, and a `RawNode` type for what the reader returns.
2. Write `reduce.rs`: which roles are kept, their plain names, labels, dropped containers and empty elements, repeated text, `on_screen`, and the 200-character cut.
3. Write the function that decides which attributes are read for each role.
4. Rust tests with made-up trees, for every rule in `requirements.md`.

## 3. Remembering the app

1. Write `front_app.rs`: the remembered app, a pure rule for when to replace it, and the `NSWorkspace` listener, started in `setup`.
2. Rust tests for the rule: another app replaces the remembered one, and Next Step never does.

## 4. Reading

1. Write `reader.rs`: find the window, then walk its children. Read the role first, then only the attributes that role is allowed.
2. Add the limits and the message timeout, and turn failures into the four errors. Give every `unsafe` block a `// SAFETY:` comment.
3. Keep the limit counting separate from the system calls, with Rust tests.

## 5. Inspector

1. Add the read command, running off the main thread and compiled only for development. Declare it in `build.rs`, and allow it in a new `capabilities/inspector.json` for the `inspector` window only.
2. Create the inspector window from Rust, only in development. Closing it doesn't quit the app; closing the strip still does.
3. Add `inspector.html` and `src/inspector/`. Leave them out of the production inputs in `vite.config.ts`.
4. Vitest tests: a result, an empty label, a cut-short result, each error, Refresh, nothing read before Refresh, and axe.
5. Rust tests: the inspector's capability covers only the inspector, and the strip's capability is unchanged.

## 6. Try it on real apps

1. Run `npm run tauri dev` and read System Settings, Finder, TextEdit and Safari.
2. Record the number of elements, the time taken and anything missing under "Results" in `validation.md`. Don't copy personal content into it.
3. Fix label or role rules that make controls impossible to recognise, with a test for each.

## 7. Housekeeping

1. Add a phase 5 paragraph to "Relation to other specs" in `specs/design.md`, and a short note on the inspector to the README.
2. Tick phase 5 in `specs/roadmap.md`, and mark the "Clicking the strip still activates Next Step" finding in the phase 3b `validation.md` as handled.
3. Run `npm run format` and `npm run format:rust`, then `npm run check`.
4. Run the `changelog` skill before merging.
