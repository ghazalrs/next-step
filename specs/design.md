# Design

How Next Step looks and speaks on screen. It describes the **floating strip**, the design chosen on 2026-12-09 to replace the tall side panel. Phases that build UI should follow it. Where a phase spec disagrees, update one of them so they match.

Mockups and a clickable prototype are on the "Style directions" page of the [Next Step mockups canvas](https://claude.ai/artifact/QbQczPeUFiGhoLjMG394wD), under "Chosen: the strip at the top centre". The mockups use Inter as a stand-in font. The app uses the system font. The sizes and colours below were measured from the prototype at 1× (2026-12-09).

## Idea

Next Step is one see-through strip at the top centre of the screen. It shows one sentence at a time and changes in place as the task moves on. It stays small so it never hides the thing the user is looking for, and it always sits in the same place so the user knows where to look.

The thing to click is shown on the screen itself by the overlay (phase 3), with an amber outline. The strip says what to do; the outline shows where.

## Principles

1. **One sentence.** Each state is a single short sentence, with at most two buttons. Never a list or a paragraph.
2. **Ask, don't suggest.** The first thing the user sees is a plain question: "What would you like to do?". No example goals or shortcuts.
3. **Amber means "here".** Amber is used only for the target: the target's name in the sentence, and the outline on screen. Nothing else is amber, apart from the off-track dot.
4. **Never blame.** Mistakes are "no harm done" and come with the way back. Waiting is "take your time".
5. **Always show watching.** A dot shows whenever Next Step is looking at the screen, and Pause is always one click away while it is.

## Placement and window

| Property | Value                                                                                                     |
| -------- | --------------------------------------------------------------------------------------------------------- |
| Position | Horizontally centred on the main screen, 12 logical px below the menu bar                                 |
| Width    | Fits its content, up to 820 logical px. Longer text wraps to a second line. The Ask state is 630 px wide. |
| Height   | Fits its content: 60 px for one line (1 px border, 9 px, a 40 px button, 9 px, 1 px border)               |
| Shape    | Fully rounded pill, 26 px corner radius                                                                   |
| Window   | Frameless, transparent, always on top, visible on all Spaces (full-screen apps' too), not resizable       |
| Moving   | Not draggable for now. It stays where users expect it.                                                    |

## Look

All values are theme tokens in `src/styles.css`. Components use the tokens, never raw values.

| Token            | Value                                                                                                                                                               | Use                                                                                                     |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Strip surface    | `rgb(10 10 12 / 0.7)`, no blur                                                                                                                                      | Strip background. The desktop shows through.                                                            |
| Strip border     | 1 px `rgb(255 255 255 / 0.18)`                                                                                                                                      | Keeps the edge visible over dark wallpapers                                                             |
| Text             | `#ffffff`, 16 px, weight 500, with a `0 1px 2px rgb(0 0 0 / 0.45)` shadow                                                                                           | Main sentence                                                                                           |
| Muted text       | `rgb(255 255 255 / 0.8)`                                                                                                                                            | Lead-ins such as "Take your time.", step count                                                          |
| Placeholder      | `rgb(255 255 255 / 0.7)`                                                                                                                                            | "What would you like to do?" in the empty text box                                                      |
| Target           | `#ffc670`                                                                                                                                                           | The target's name in the sentence                                                                       |
| Primary button   | `#ffffff` background, `#0e0e10` text, 15 px weight 600                                                                                                              | The one action to take next                                                                             |
| Secondary button | `rgb(255 255 255 / 0.16)` background, white text                                                                                                                    | Cancel, Not now, Stop, Show me (in a step), icon buttons                                                |
| Disabled button  | The same button at 50% opacity                                                                                                                                      | Start before there is text                                                                              |
| Button size      | 40 px tall, fully rounded; icon buttons 40 px circles                                                                                                               | All buttons                                                                                             |
| Watching dot     | `#4ade80`, 8 px                                                                                                                                                     | Next Step is looking at the screen                                                                      |
| Off-track dot    | `#ffb547`, 8 px                                                                                                                                                     | The user took a wrong turn                                                                              |
| Paused dot       | `#9ca3af`, 8 px                                                                                                                                                     | Not looking                                                                                             |
| Success mark     | `#4ade80` tick in a `rgb(74 222 128 / 0.2)` circle, 30 px                                                                                                           | Step worked, all done                                                                                   |
| Working dots     | Three 6 px dots, 4 px apart. Each brightens from 30% to 100% white in turn, a 1.2 s wave with 0.2 s between dots. With "Reduce motion": still, at 100%, 60% and 30% | Working out the steps                                                                                   |
| Focus ring       | 2 px `#ffc670`, 2 px offset                                                                                                                                         | Every button, with `focus-visible`. Not the text box: it's the only one, and its cursor shows the focus |
| Font             | System font (SF Pro)                                                                                                                                                | All text                                                                                                |

Padding is 20 px at the start and 8 px at the end, and the content is centred vertically (9 px above and below a button). Items are 12 px apart. Use logical (start/end) properties so the strip works right to left later.

### Order inside the strip

Every state is laid out the same way, from the start:

1. **Leading mark** (optional): the watching, off-track or paused dot, the working dots, or the success tick. It's 12 px from the sentence.
2. **Sentence**, which takes the free space and wraps to a second line when it's too long. The strip then grows taller and stays a pill.
3. **Step count** (optional), in muted text, such as "2/3".
4. **Buttons**, secondary before primary, with icon buttons (Pause, Close) last.

The Ask state has no leading mark: its text box starts where the sentence would.

## On-screen highlight

Drawn by the overlay window around the target element's frame.

- A 2 px `#d97706` outline, 5 px outside the element's frame, 12 px corner radius.
- A soft glow that pulses every 1.8 s (`0 0 0 3px` to `0 0 0 10px` of `rgb(217 119 6 / 0.35)` fading to `0.08`).
- **Show me** makes it pulse fast (0.45 s) for 1.6 s.
- With "Reduce motion" on in macOS, no pulse: a steady 6 px glow. The same goes for the working dots, which stay still.
- Shown only while the dot is green or amber. Hidden when paused.

## States

The strip has nine states. Words in **bold** are the target, shown in amber. Buttons are listed in order, with the primary one last.

| #   | State                 | When                                                          | Dot          | Sentence                                                                                                                                                                                                                                                                       | Buttons                                     |
| --- | --------------------- | ------------------------------------------------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 1   | Ask                   | Launch, and after a task ends                                 | none         | Text box with the placeholder "What would you like to do?"                                                                                                                                                                                                                     | Start (disabled until there is text), Close |
| 2   | Permission            | After Start, whenever the Accessibility permission is missing | none         | "Next Step needs to see your screen to point things out. It never clicks for you." After Open Settings: "Turn on Next Step in the list. Your Mac may ask for your password." If Settings can't be opened: "Open System Settings, then Privacy & Security, then Accessibility." | Not now, Open Settings                      |
| 3   | Working out the steps | While the plan is requested                                   | working dots | "Working out the steps for "_goal_"", after the working dots                                                                                                                                                                                                                   | Cancel                                      |
| 4   | Step                  | Each step                                                     | green        | "Click **Wallpaper** in the list on the left", then "2/3" in muted text                                                                                                                                                                                                        | Show me, Pause (icon)                       |
| 5   | Step worked           | The success condition is met                                  | none         | Tick and "That worked". The strip shrinks to fit.                                                                                                                                                                                                                              | none                                        |
| 6   | Wrong turn            | The screen changed but not as the step expects                | amber        | "That's Wi‑Fi, no harm done. Click **Wallpaper** instead."                                                                                                                                                                                                                     | Show me (primary), Pause (icon)             |
| 7   | Nudge                 | Nothing changed for 12 s during a step                        | green        | "Take your time. **Wallpaper** is near the bottom of the list on the left."                                                                                                                                                                                                    | Show me (primary), Pause (icon)             |
| 8   | Paused                | The user pressed Pause                                        | grey         | "Paused. Not looking at your screen."                                                                                                                                                                                                                                          | Stop, Resume                                |
| 9   | All done              | The last step worked                                          | none         | Tick and "All done. You changed your wallpaper yourself."                                                                                                                                                                                                                      | Something else                              |

Words in _italics_ are filled in at run time. What the user clicked by mistake (Wi‑Fi above) is plain white text: only the target is coloured. In All done, the model (phase 7) turns the goal into a past-tense phrase, "You changed your wallpaper yourself." If it can't, the sentence is "All done. You did it yourself."

The "every state" mockup sheet was drawn before some of these rules, and leaves out Close in Ask, Not now in Permission, the dot and Pause in Nudge, Pause in Wrong turn, and Stop in Paused. This table wins: Pause must always be one click away while Next Step is watching (principle 5).

### Flow

- Ask → Start → Permission (only if it's missing) → Working out the steps → Step 1.
- Permission → the user turns it on in System Settings → Working out the steps, by itself, with the goal they typed.
- Step → the user clicks the target → Step worked (1.3 s) → the next Step, or All done after the last one.
- Step → the user clicks something else → Wrong turn. Clicking the target from there counts as success.
- Step → 12 s with no change → Nudge. Show me goes back to Step.
- Any state with Pause → Paused. Resume returns to the state before. Stop returns to Ask.
- Cancel, Not now, Close and Something else all return to Ask.

## Writing

- Start with the action: "Click **Wallpaper**", not "Now you need to find…".
- Say where to look in everyday words: "in the Dock at the bottom", "in the list on the left".
- Name things as they appear on screen, with the same capitals.
- No jargon: not "sidebar", "menu item", "UI" or "element".
- After a mistake, say what happened, that it's fine, and what to do: "That's Wi‑Fi, no harm done. Click Wallpaper instead."
- The model writes the step sentences (phase 7). Its prompt should include these rules and ask for one sentence of at most about 12 words.

## Accessibility

- The strip is a region labelled "Next Step". Each new sentence is announced with `role="status"`, so VoiceOver reads it without moving focus.
- Icon-only buttons have labels: "Pause", "Close Next Step".
- Everything works with the keyboard: Tab to move, Enter or Space to press, Enter to submit the goal.
- Text keeps at least 4.5:1 contrast against what's behind the strip. The tint was 55% at first, but over a white window that gave white text about 4.4:1 and the placeholder about 2.7:1, so it is 70% and the placeholder 70% white: about 7.6:1 and 4.6:1 over white.
- Respect "Reduce motion" (no pulse) and "Increase contrast" (raise the tint to 85% and the border to 40% white).

## Open questions

- **Way out.** Close only shows in the Ask state. Decide whether the strip needs a Close in every state, or whether Stop (from Paused) and ⌘Q are enough.
- **Notch screens.** On MacBooks with a camera notch, check that the strip clears it and still reads as centred.
- **Several screens.** Decide whether the strip follows the screen the target is on, or stays on the main screen.
- **Steps before the window opens.** On the first step the target may be in the Dock, far from the strip. Test whether users find it from the outline alone.

## Relation to other specs

Phase 2 (`specs/2026-12-09-floating-strip/`) builds the strip itself in `src/strip/`: the window, its placement, the look, the Ask state, and "Working out the steps" as a placeholder that waits until Cancel. It replaced the earlier 360×520 side panel before that was merged. The other states arrive with the phases that give them something to do (see `specs/roadmap.md`), and the window starts sizing itself to its content with the Step states.

Phase 3 (`specs/2026-12-09-click-through-overlay/`) builds the overlay in `src/overlay/`: a second, full-screen, click-through window on the main screen that draws the on-screen highlight around one fixed test rectangle, with the pulse and the steady "Reduce motion" glow. Closing the strip quits the app, overlay included. "Show me" arrives with the Step states, hiding the outline while paused with phase 6, and real targets with phase 9, which removes the test rectangle.

Phase 3b (`specs/2026-12-11-full-screen-apps/`) turns both windows into non-activating macOS panels in `src-tauri/src/panel.rs`, so they also show on another app's full-screen Space. Clicking the strip leaves the full-screen app on its Space, and its buttons work on the first click, even when another app is active. Nothing about their look changes.

Phase 4 (`specs/2026-12-15-accessibility-permission/`) adds the Permission state in `src/strip/PermissionState.tsx`, backed by `src-tauri/src/permission.rs`. The strip checks on every Start, and once a second while Permission is showing. The two sentences after Open Settings are plain white, because nothing is outlined on screen.

Phase 5 (`specs/2026-12-16-accessibility-tree/`) reads the front window's accessibility tree in `src-tauri/src/screen/`, from the last active app that isn't Next Step (`src-tauri/src/front_app.rs`). The result is shown only in a developer's inspector window (`src/inspector/`), which isn't in release builds. The strip and the overlay don't change.

Phase 5b (`specs/2026-12-16-menu-bar-and-dock/`) adds the front app's menu bar, open menus, Apple's menu bar icons and the Dock to that list, each element marked with its area. The items of closed menus are never read. Only the inspector changes: it gets an Area column and a "Refresh in 3 seconds" button.
