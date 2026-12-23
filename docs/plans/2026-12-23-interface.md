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
- [ ] 6. Tabs under the title bar: switch, close, reorder, tab menu, same names, unsaved mark, keyboard map and F6 order.
  Files: `ui/src/tabs/`, `ui/src/keys.ts`
  Test: `open_twice_switches`, `same_names_show_folder`, `f6_order_includes_bar`
  Verify: `npm test` -> pass
  Progress: logic and the three tests done (`ui/src/tabs/tabs.ts`, `nextZone` in `ui/src/keys.ts`). Left, not started:
  - `tabs/Tabs.svelte`: tablist with arrows, close button and middle click, tab menu on `contextmenu` (reuse `menu/Menu.svelte` with a heading prop; only Close, Move left, Move right work today), warning mark from a `marked` set (task 7 fills it), 128px minimum then scroll, current tab kept in view.
  - `Main.svelte`: tabs replace the single open note. Keep each open note's read result while its tab is open (task 7 needs its version); create the tab before reading, so a failed read shows in the tab. A restored note that is gone shows "“X” is no longer here." with Close.
  - `Editor.svelte` and `editor/state.ts`: forget a closed note's state, restore the caret for restored tabs, keep scroll with `view.scrollSnapshot()`.
  - Saved tabs: add `saveTabs` to `start/shell.ts` and `start/tauri.ts` (`session_save_tabs`), restore them when the folder is ready, save on each change and on window blur.
  - `Layout.svelte`: `data-zone` on tabs, list, note and margin; `cycle(by)` for F6 and Shift+F6; Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+W in the command list.
- [ ] 7. Saving: autosave after 1 s idle and at most 10 s, one save in flight, save on tab switch and close, Ctrl+S, recovery text every 300 ms with edit numbers, status line.
  Files: `ui/src/save/`, `ui/src/status/`
  Test: `saves_after_idle_and_at_10s`, `one_save_in_flight`, `typing_during_save_stays_unsaved`, `ime_composition_is_not_cut`, `tab_switch_close_and_ctrl_s_save`
  Verify: `npm test` -> pass
- [ ] 8. Problem bars and the "not saved" and "Close" dialogs, window close and folder switch held until text is safe, announcements.
  Files: `ui/src/problems/`, `ui/src/dialogs/`, `src-tauri/src/session/`
  Test: one test per row of "Problems with a note"; `failed_save_on_hidden_tab_is_marked`; `close_never_drops_unsaved_text`; `reload_clears_undo`
  Verify: `npm test` -> pass
- [ ] 9. Settings dialog and theme choice.
  Files: `ui/src/settings/`
  Test: `theme_follows_windows_unless_fixed`
  Verify: `npm test` -> pass
- [ ] 10. Check the screens with the fake engine in a browser: 1440, 1024 and 720 wide, both themes, 200%, keyboard only. Fix the three worst problems and polish once.
  Files: `ui/`
  Test: none: visual check
  Verify: `npm run check`; `npm test`; `npm run build` -> pass, screenshots shown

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
