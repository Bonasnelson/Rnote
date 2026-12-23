# Plan: interface part, phases 0 (base) and 1 (safe text)
Spec: `docs/requirements/PRD.md` 1-3, 5, 6, 14; `docs/ux-flows.md`; `DESIGN.md`

Owns: `ui/`, `src-tauri/src/session/`. Starts after tasks 1 and 2 of the engine plan are on `main`. Shared files and the contract change only after agreement.

- [x] 1. Theme tokens for both themes, shipped font and icons, three-area layout with narrow-width panels.
  Files: `ui/src/theme/`, `ui/src/layout/`
  Test: `token_contrast` (text pairs at least 4.5:1, control outlines 3:1)
  Verify: `npm test`; `npm run build` -> pass
  Done: `npm test` -> 8 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built. Screens seen in headless Edge (dark 1440 and 1000, light 720): panel opens, Esc closes it, focus returns, no console errors.
- [x] 2. Fake engine behind the contract types, with switches to force each error and event.
  Files: `ui/src/engine/`
  Test: shared scenarios for phase 1 (`scenarios_phase1`)
  Verify: `npm test` -> pass
  Done: `npm test` -> 23 passed (8 shared scenarios among them); `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built.
- [x] 3. One real editor screen: source highlighting, hanging marks, wide marks, line wrap, undo per note, zoom. The owner checks it; `DESIGN.md` is corrected only with their agreement. Ends phase 0.
  Files: `ui/src/editor/`
  Test: `highlighting_keeps_text` (document unchanged), `wide_mark_is_not_hung`
  Verify: `npm test`; screenshots in both themes at 100% and 200% -> owner accepts
  Done: `npm test` -> 34 passed; screenshots in both themes at 100% and 200% -> owner accepted 2026-12-23.
- [x] 4. Shell: settings, recent folders, open tabs, cursor and window position, folder picker.
  Files: `src-tauri/src/session/`
  Test: `damaged_settings_give_defaults`, `session_round_trips`, `missing_folder_stays_listed`
  Verify: `cargo test -q session` -> pass
  Done: `cargo test -q -p rnotes session` -> 4 passed; clippy and fmt clean; the real app, moved and closed, came back at the same position and size.
- [x] 5. Start screen, file list, new note box (target folder, name errors), menu, empty, loading and error states, including a folder that cannot be read or becomes unreachable.
  Files: `ui/src/start/`, `ui/src/files/`, `ui/src/menu/`
  Test: `bad_name_says_why`, `list_sorts_folders_first`, `large_list_renders_visible_rows_only`, `unreachable_folder_keeps_the_list`
  Verify: `npm test` -> pass
  Done: npm test -> 42 passed; npm run check -> 0 errors, 0 warnings; npm run build ok; headless Edge: start, choose, tree keys, new note, name error, menu, lost, unreadable, empty, 5,000 notes (36 rows drawn), 720px at 200% dark, no console errors
- [x] 6. Tabs under the title bar: switch, close, reorder, tab menu, same names, unsaved mark, keyboard map and F6 order.
  Files: `ui/src/tabs/`, `ui/src/keys.ts`
  Test: `open_twice_switches`, `same_names_show_folder`, `f6_order_includes_bar`
  Verify: `npm test` -> pass
  Done: `npm test` -> 49 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built. Headless Edge: switch, arrows, Ctrl+Tab, close by key, button and middle click, menu move, drag, F6 order, caret and scroll kept, restore with a gone note, 720px at 200% dark, no console errors. Not tried in the desktop app.
- [x] 7. Saving: autosave after 1 s idle and at most 10 s, one save in flight, save on tab switch and close, Ctrl+S, recovery text every 300 ms with edit numbers, status line.
  Files: `ui/src/save/`, `ui/src/status/`
  Test: `saves_after_idle_and_at_10s`, `one_save_in_flight`, `typing_during_save_stays_unsaved`, `ime_composition_is_not_cut`, `tab_switch_close_and_ctrl_s_save`
  Verify: `npm test` -> pass
  Done: `npm test` -> 59 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built. Headless Edge with the fake engine: idle save, tab switch, Ctrl+S, composition held back, failed save marked and its tab kept, folder switch saves first, no console errors. Not tried in the desktop app.
- [x] 8. Problem bars and the "not saved" and "Close" dialogs, window close and folder switch held until text is safe, announcements.
  Files: `ui/src/problems/`, `ui/src/dialogs/`, `src-tauri/src/session/`
  Test: one test per row of "Problems with a note"; `failed_save_on_hidden_tab_is_marked`; `close_never_drops_unsaved_text`; `reload_clears_undo`
  Verify: `npm test` -> pass
  - Done: npm test -> 77 passed; npm run check -> 0 errors, 0 warnings; npm run build -> built; cargo test -q -> ok; cargo clippy and cargo fmt --check -> exit 0; headless Edge with the fake engine -> bars, both dialogs, window close and recovery behaved, console empty. Not tried: the desktop app's window close, a screen reader.
- [x] 9. Settings dialog and theme choice.
  Files: `ui/src/settings/`
  Test: `theme_follows_windows_unless_fixed`
  Verify: `npm test` -> pass
  Done: `npm test` -> 80 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; `cargo test -q` -> 7 passed; clippy and fmt clean. Headless Edge with the fake engine: Ctrl+, opens, arrows change the theme at once, Esc returns focus, zoom is remembered, one console error (missing favicon.ico). Not tried in the desktop app (title bar theme, settings file).
- [x] 10. Check the screens with the fake engine in a browser: 1440, 1024 and 720 wide, both themes, 200%, keyboard only. Fix the three worst problems and polish once.
  Files: `ui/`
  Test: none: visual check
  Verify: `npm run check`; `npm test`; `npm run build` -> pass, screenshots shown
  Done: `npm test` -> 80 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built. Headless Edge, extensions off: 720, 1024, 1440 and 200%, both themes, keyboard: no audit findings, no console errors. Fixed: folder errors hidden below 900px; long note names scrolled the dialog sideways; focus not returned to the note; list scroll `TypeError`. Not tried: desktop app, screen reader, outside design review.

## Review focus
- A save fails on a tab that is not visible -> marked and counted; task 8.
- An outside change arrives while typing -> bar appears, typing continues, nothing overwritten; task 8.
- Typing with an input method (CJK) while autosave runs -> composition not broken; task 7.
- Thousands of notes -> the list stays responsive; task 5.
- Very long note names -> cut with a tooltip, layout holds; task 6.

## Notes while building
- Note headings are 700: the shipped font has no 650. The owner agreed and `DESIGN.md` says so (2026-12-23).
- Icons are in `ui/src/theme/icons.ts`; add the component when a screen first shows one.
- Panel shortcuts (task 6) call `flip()` in `Layout.svelte`. The "Menu" button arrives with task 5.
- The folder picker needs no Rust: task 5 calls `open({ directory: true })` from `@tauri-apps/plugin-dialog`, already allowed by the capabilities.
- Shell commands: `session_load`, `session_open_folder`, `session_forget_folder`, `session_save_tabs`, `session_save_look` (`src-tauri/src/session/mod.rs`). The TypeScript side arrives with the screens that use them.
- Vitest reads CSS imports as empty, so the contrast test reads `tokens.css` from disk.
- Nested list items indent 1.5em per level, wrapped lines included. Accepted with the screen; `DESIGN.md` does not say.
- `ui/src/demo.ts` is the sample note on screen until task 5. Zoom is remembered from task 4 on.
- Task 5: the menu lists only commands that work today; each later task adds its own to the list in `ui/src/Main.svelte`. Shortcut names come from `chord` in `ui/src/keys.ts`.
- Task 5: zoom is still not saved through `session_save_look`; wire it with the settings in task 9.
- Task 5: in a browser, `window.fake` reaches the fake engine's switches for checks. In the desktop app the engine still answers "Not available yet" until it is connected.
- Task 6: tabs are reordered by dragging with pointer events; HTML5 drag needs `dragDropEnabled: false` in the shared Tauri config.
- Task 6: tabs and carets are saved on each tab change and window blur. Task 8 must also save them when it holds the window close.
- Task 6: closing a tab drops its unsaved edits until task 7 saves them. `Tabs.svelte` gets an empty `marked` set; task 7 fills it.
- Browser checks use headless Edge over the DevTools protocol (Node's built-in WebSocket), from a throwaway script outside the repository.
- Task 7: the status line shows "Saving…" while text waits for the timer, and "Not saved" only after a write failed.
- Task 7: until task 8 asks, a note that cannot be saved keeps its tab and stops a folder switch without a message. Closing the window can still lose up to a second of typing outside the recovery copy.
- Task 7: `save/saver.ts` stops writing a note after `conflict` or `not_found`; task 8's bar answers lift that. It has no reload or "their version" operation yet.
- Task 7: a conflict with `theirCopy` counts as saved. Task 8 should tell the user about that copy; `docs/ux-flows.md` has no row for it.
- Task 7: recovery text from an earlier run is not read yet, and read-only notes can still be typed in; both belong to task 8's bars.
- Task 8: added a bar for a conflict whose other version was kept as "(their copy)"; `docs/ux-flows.md` still has no row for it. Recovery copies are read when the folder opens. The window is held by `session_hold_close` once the interface listens, and closed by `session_close`.
- Task 9: a fixed theme also sets the native title bar (`set_theme` in `session/mod.rs`, so no new capability). Zoom is saved with the theme through `session_save_look`.
- Task 10: below 900px a file list that shows an unreadable or lost folder stays docked (`pin` in `Layout.svelte`), so the message is in sight. `DESIGN.md` only speaks of overlays there.
- Task 10, left for the final review: the empty page and `docs/ux-flows.md` mention Ctrl+P, but the quick switcher is not built. The dev server has no `favicon.ico`, which shows as a console error in browser checks.

## Final review (in progress)
The diff against `main` was read on 2026-12-23: no Critical issue found. Not read: test files, `editor/decorate.ts`, `editor/theme.ts`. No checks were run in this pass.

Important, to fix:
- [x] Tab leaves the note instead of indenting. `docs/ux-flows.md` "Keyboard" says Tab indents and F6 is the way out. `ui/src/editor/state.ts` binds only `defaultKeymap` and `historyKeymap`, and `defaultKeymap` has no Tab key (checked). Add `indentWithTab` from `@codemirror/commands`, failing test first in `editor.test.ts`.
  Done: `npx vitest run ui/src/editor/editor.test.ts` -> 17 passed (new test failed first); headless Edge: Tab indents and keeps focus, Shift+Tab undoes it, F6 leaves the note.
- [x] The empty page (`ui/src/Main.svelte`, "No note open…") tells the reader to press Ctrl+P, which does nothing. Name the file list instead until the switcher exists; leave the spec as it is.
  Done: text change; seen in headless Edge at 1440 wide.
- [x] Below the docked widths the note's text was drawn over the open file list panel (`layout/Layout.svelte`: `main` is positioned and comes later in the page). Found in the screenshots for the UI review.
  Done: two `z-index` values, no test (styling); headless Edge at 720 x 480: file list and margin panels cover the text.

Minor, report only:
- `saveCopy`: a save timer firing while the copy is written can leave the moved note with the original's version, giving one false "changed" bar.
- A note with no unsaved edits that is deleted outside gets no recovery copy.
- A file reverted outside to the base version keeps its "changed" bar, and "Keep mine" then asks twice.
- "Use theirs" answered after switching tabs drops undo, although the hint promises Ctrl+Z.
- A window never closed unmaximized does not reopen maximized (`place` in `session/mod.rs`).
- An unreadable settings file gives defaults, and the next write replaces the recent folders.
- `saveAll` has no caller in the app; the comment on the sample note in `demo.ts` is out of date.

Checks after these fixes (2026-12-23): `npm test` -> 81 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; `cargo test -q` -> 7 passed; clippy (warns about unused dependencies in `crates/engine`) and fmt -> exit 0; headless Edge -> only the missing `favicon.ico` in the console.

### UI review findings
The owner chose the recommended ones (2026-12-23):
- [x] A: 2, 3, 11, 12 (styling)
  Done: styling, no test; headless Edge: the file list stays put when the first tab opens, "Menu" stays put when the save words appear, the bar's words are in text colour with a red icon and line up with the note, the background tab icon is red.
- [x] B: 4 and 5, 8, 9 (words and states)
  Done: `npm test` -> 83 passed (4 failed first); `npm run check` -> 0 errors; headless Edge: empty, unreadable and lost folders each say what is wrong with one working primary button (empty and unreadable also at 720 x 480), "Back to my version" returns to the unsaved text. The bar on that tab first read out the internal tab name to screen readers; fixed.

Checks after the UI fixes (2026-12-23): `npm test` -> 83 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built (chunk size warning); `cargo test -q` -> 7 passed; clippy and fmt -> exit 0; headless Edge -> only the missing `favicon.ico` in the console.

The list, as reviewed:
Recommended now:
- 2. With no tab the tab strip is not drawn, so the file list jumps 32px on the first click. Always draw the strip.
- 3. The "Menu" button moves as the save words change. Put the buttons before the words in the status line.
- 4. Unreadable or empty folder: the page still says to choose a note in the list. Say what is wrong in the middle of the page, with the one button that helps.
- 5. Below 900px an empty folder hides "New note" (PRD 1). Fixed by 4.
- 8. "Keep both" and "Keep for later" are not explained. Add a sentence for each.
- 9. "View theirs" opens a read-only tab that says nothing. Add a bar with "Back to my version" (new wording, not in `docs/ux-flows.md`).
- 11. The bar's words are red; `DESIGN.md` says normal text colour, red icon only. Also line the bar up with the note's text.
- 12. The "not saved" icon on a background tab is grey. Make it the error colour.

Small, optional:
- 13. "Notes" and "Links and graph" look the same open or closed.
- 14. The empty-page sentence sits in the corner, not where a note's first line is.
- 15. New note has Cancel before Create; other dialogs put the primary first.
- 18. Recent folders: paths are 11px (should be 12px); the broken folder's button outweighs the working folder.
- 19. "Not saved" and "1 note not saved" describe the same note twice.
- 21. Strikethrough also crosses out its `~~` marks.

Needs the owner's design call (recommend leaving for now):
- 1. "Links not counted yet." looks stuck until links exist. It is the wording in `docs/ux-flows.md`; only hiding the two headings with no note open is worth doing.
- 6. Nothing on the main screen names the open folder. Could go in the window title.
- 7. The first screen does not say what the app is.
- 10. Tabs that scroll away have no cue; an overflow list would be a new feature.
- 16. Settings has no visual hierarchy.
- 17. Menu has no grouping and does not list F6.
- 20. New note: large gap under the name, and "Notes folder" reads vaguely.

### Second UI review (after those fixes), awaiting the owner's choice
One finding dropped: the outline on the side panel appears only with a scripted click, not a real one.

Recommended:
- [ ] 1. With no saved position the caret starts before the front matter and title, so typing breaks them.
- [ ] 2. The menu lacks F6, Shift+F6, Undo and Redo (`docs/ux-flows.md`: every command).
- [ ] 3. "Saved" or "Not saved" plus "1 note not saved" reads as a conflict. Hide the count when the current note is the only one.
- [ ] 4. "No note open" has no button, and says "file list" where the control is "Notes".
- [ ] 5. Folder messages: two button labels, no icon on the page, no "Choose another" on the page when the folder is lost.
- [ ] 6. A lost folder does not say the notes are safe.
- [ ] 7. New note dialog: put Create first, quote the bad character, make the top folder's option clearer.

Design decisions:
8. Show folder errors on the page only (the spec puts them in the file list). 9. Hide the margin until links are counted. 10. Conflict bar: explanation in text colour at 13px, a line per action, reordered. 11. Start screen: name the app and say notes stay Markdown files. 12. Recent folders that look clickable. 13. Bar icons: red for failures only. 14. Backdrop behind dialogs. 15. Folder name above the file list. 16. A "More tabs" button. 17. Quieter status buttons that show their open state. 18. Menu groups, anchored to its button.

Small:
19. Active tab semibold. 20. Dialog field labels regular. 21. Settings: "Change folder" under the path. 22. Empty-state text on the note's text edge. 23. Strikethrough leaves `~~` alone.


## Approved by the owner on 2026-12-23, to build before the join
Numbers are from the first UI review, not the list above. Check each against the current code first. The second review's other items are not approved.

- [x] C: small fixes.
  13: "Notes" and "Links and graph" look the same open or closed. 14: the empty-page sentence sits in the corner, not where a note's first line is. 15: New note puts Cancel before Create; other dialogs put the primary first. 18: recent folder paths are 11px (should be 12px), and the broken folder's button outweighs the working folder. 19: "Not saved" and "1 note not saved" describe the same note twice. 21: strikethrough also crosses out its `~~` marks.
  Verify: `npm test`; `npm run check`; `npm run build`; headless Edge
  Done: npm test -> 85 passed; npm run check -> 0 errors, 0 warnings; npm run build -> built; headless Edge with the fake engine -> each item seen, no console errors but the missing favicon
- [x] D: design choices, smallest version of each.
  1: hide the two link headings when no note is open. 6: folder name in the window title. 7: one sentence on the first screen saying what RNotes is. 10: fade the edge of the tab strip when tabs are scrolled out of view; no overflow list. 16: Settings gets section headings and clearer spacing. 17: group the menu entries and list F6. 20: close the gap under the name in "New note" and reword "Notes folder".
  Verify: as for C, plus `cargo test -q`, clippy and fmt
  Done: as for C; cargo test -q -> 7 passed, 0 failed; clippy exit 0; cargo fmt --check exit 0. The window title was seen with the fake shell only, not in the desktop app
