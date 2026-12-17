# Requirements: Read the accessibility tree

Branch: `phase-5-accessibility-tree`
Roadmap item: **5. Read the accessibility tree.** Read the frontmost window's accessibility tree from Rust and reduce it to role, label and frame for each element. Show it in a dev-only view. Clicking the strip makes Next Step the active app, so remember the last app that wasn't Next Step and read that one.

## Context

Phase 4 added the Accessibility permission (`src-tauri/src/permission.rs`). This phase is the first to use it. It reads the window the user is working in and turns it into a short list of elements that later phases build on: phase 6 adds the privacy guard, phase 7 sends the list to the model, phase 9 highlights an element by its frame, and phase 11 reads again to check a step.

What shapes the design:

- **Finding the window.** Clicking the strip activates Next Step (a finding from phase 3b), so the frontmost app is often Next Step itself.
- **Names live in different places.** A button usually has a title. A switch or a list row often has none, and is named by the text beside or inside it. That text is in the `AXValue` attribute of an `AXStaticText` element.
- **`AXValue` also holds what the user typed** in text fields, so it can only be read for static text.
- **Reading can be slow or hang.** Every attribute is a message to the other app, which may be busy, and some windows have thousands of elements.
- **In `npm run tauri dev`, macOS checks the permission of the app that launched it** (Terminal or VS Code), so that app needs the permission for the dev view to work.

## In scope

- **Remembering the app:** a new `src-tauri/src/front_app.rs` listens for app activation from `NSWorkspace` and remembers the last app that isn't Next Step. At launch it starts with the frontmost app, if that isn't Next Step.
- **Reading:** a new `src-tauri/src/screen/` module. `reader.rs` (macOS only) reads the remembered app's focused window, or its main window if none is focused, into a plain Rust tree. `reduce.rs` (every platform, no system calls) turns that into the result.
- **Result:**

  | Type         | Fields                                                                                                          |
  | ------------ | --------------------------------------------------------------------------------------------------------------- |
  | `ScreenTree` | `app` (name), `window` (title), `elements`, `truncated`                                                         |
  | `Element`    | `id` (its number in this reading), `depth`, `role`, `label`, `frame` (`x`, `y`, `width`, `height`), `on_screen` |

  Elements are listed in the order the app gives them. Frames are in points from the top left of the main screen, as macOS reports them.

- **What is kept:** controls (buttons, checkboxes, switches, radio buttons, text fields, pop-up and menu buttons, sliders, links, tabs, list rows, menu items), images that have a label, and visible text. Layout containers are dropped and their children move up. Roles become plain names such as `button`, `switch` and `text`. Anything with no size is dropped, and so is text with nothing in it.
- **Labels**, first one found: the title, the text of the element that titles it, the description, the name of the file it stands for (`AXFilename`, in Finder), the text inside it (rows, cells, buttons and links), then the placeholder (text fields). The window's close, minimize, zoom and full-screen buttons have no name of their own, so they get a standard one. Text that became its parent's label isn't listed again. A control without any label is kept with an empty one. Labels are cut at 200 characters.
- **Never read:** the value of anything except static text, so nothing typed in a field is ever read. Which attributes are read for each role is decided in one function, with tests.
- **Scrolled-out elements** are kept with `on_screen: false`. An element is on screen if its frame overlaps the window and every scroll area it's in.
- **Limits:** at most 5,000 elements visited, 60 levels deep and 2 seconds in total, with a short timeout for each message. Past a limit, what was read is returned with `truncated: true`. Reading runs off the main thread, so the strip never freezes.
- **Errors**, each with its own plain message: no permission, no app to read yet, the app has no window, and the app isn't responding.
- **Dev-only view:** a separate, ordinary, resizable window called "Next Step inspector", which exists only with `npm run tauri dev`:
  - `inspector.html` and `src/inspector/`, with a Refresh button. It shows the app, the window title, the number of elements, how long reading took, whether the result was cut short, and a table of id, role, label and frame, indented by depth, with scrolled-out elements dimmed.
  - It reads only when Refresh is pressed.
  - Neither the window, its page nor its command is in a release build.
- **Privacy:** the result stays in memory and in the inspector. It's never logged, saved or sent. Test data is made up, never copied from a real screen.
- **Least privilege:** the read command is allowed for the inspector only. The strip and the overlay can't call it.
- **Roadmap:** a new phase 5b for the menu bar and the Dock.

## Out of scope

- The menu bar, open menus, the Dock and the desktop (phase 5b).
- The password guard, the "watching" dot and Pause (phase 6). This phase reads only when the developer presses Refresh.
- Sending anything to the model (phase 7).
- Drawing outlines from frames, display scaling and several screens (phase 9).
- Reading again when the screen changes (phase 10).
- The state of a control, such as whether a switch is on (phase 11).
- Switching on accessibility in apps that keep it off until asked, such as some Chrome-based apps. Note what they return, and leave them.
- Any change to the strip or the overlay.
- Windows and Android.

## Decisions

| Decision              | Choice                                                          | Reason                                                                                        |
| --------------------- | --------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Branch                | From `main`, after phase 4 is merged                            | Same as earlier phases. Chosen by the user.                                                   |
| Dev view              | A separate window, only in `npm run tauri dev`                  | Easy to read, and the strip stays as designed. Chosen by the user.                            |
| Elements kept         | Controls and visible text, no containers                        | Many rows and switches are named only by the text beside them. Chosen by the user.            |
| Coverage              | The front window only, with the menu bar and Dock in a phase 5b | Keeps this phase small, and the rest is ready before planning in phase 7. Chosen by the user. |
| Which app             | Remember the last active app that isn't Next Step               | From the roadmap. It also covers launching Next Step and switching to it with ⌘-Tab.          |
| Shape                 | A flat list with a depth, not nested                            | Easier to show, trim and number, and shorter to send to the model later.                      |
| Scrolled-out elements | Kept and marked                                                 | The target may need scrolling to, and phases 7 and 9 need to know that.                       |
| Reading and reducing  | Separate modules; only the reader talks to macOS                | The rules can be tested without a screen, like `panel_spec`.                                  |
| Native code           | Own code with the `objc2` crates that already come with Tauri   | No new packages, as in phases 3b and 4.                                                       |
| Refreshing            | By button only                                                  | Nothing is read unless the developer asks. Live updates are phase 10.                         |
