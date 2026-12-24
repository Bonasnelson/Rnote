# Plan: the rest of the second UI review

The owner asked on 2026-12-23 to fix the 8 partly fixed and 11 unfixed findings. Numbers are those of "Second UI review" in `docs/plans/2026-12-23-interface.md`. Status comes from a check reported on 2026-12-23 (`npm test` 85 passed, `npm run check` 0 errors, headless screenshots; desktop app not tried). Check each item against the current code first.

Files named are where to look first. Logic changes get a failing test first; styling needs none. After each task: `npm test`, `npm run check`, `npm run build`, and browser QA on the screens touched. `DESIGN.md` and `docs/ux-flows.md` change only where an item here differs from them; say which lines when reporting.

Engine plan task 10 (cold start after a reboot) is still open and does not block this plan.

- [x] 1. Finding 1, the most serious: with no saved position the caret starts after the front matter and title, so typing cannot break them.
  Files: `ui/src/editor/state.ts`, `editor.test.ts`, `ui/src/Main.svelte`
  Verify: tests for a note with front matter and title, title only, neither, and a saved position (kept as it is)
  Done: `npm test` -> 93 passed (5 failed first); `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge: typing in a newly opened note with front matter goes under the title. A saved cursor of 0 counts as none, so tabs saved by the earlier build are protected too.
- [x] 2. Findings 2 and 18, menu: add Shift+F6, Undo and Redo (F6 is there); anchor the grouped menu to its button, not mid-window.
  Files: `ui/src/menu/Menu.svelte`, `ui/src/Main.svelte`, `ui/src/keys.ts`
  Done: `npm test` -> 93 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge: menu sits above its button and inside the window at 1440, 720x480 and 360x240, Esc returns focus to it, Undo, Redo and Previous area work, no console errors but the missing favicon.
- [x] 3. Findings 4, 5, 6 and 8, empty page and folder errors: "No note open" gets a button and says "Notes", not "file list"; one set of button labels and an icon on the page; "Choose another" on the page when the folder is lost; a lost folder says the notes are safe; folder errors show on the page only, not also in the file list.
  Files: `ui/src/Main.svelte`, `ui/src/files/FileList.svelte`, `ui/src/files/problems.ts`, `ui/src/layout/Layout.svelte` (`pin` docks the list to keep its error in sight)
  Done: `npm test` -> 93 passed (1 failed first); `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge at 1440 and 720x480 with the fake engine: no note open, lost (with and without a note, typed text kept) and unreadable, no console errors but the missing favicon. `docs/ux-flows.md` changed: the three "States" rows for File list, Notes folder lost and Note. `pin` is gone; a lost folder under an open note shows as a bar above it. Screenshots not looked at.
- [x] 4. Findings 10 and 13, bars: the conflict explanation in text colour at 13px with a line per action, reordered (no order was recorded; proposed: the choices that lose nothing first); red icons for failures only.
  Files: `ui/src/problems/bars.ts`, `Bar.svelte`, `bars.test.ts`
  Done: `npm test` -> 93 passed (3 failed first); `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge: conflict bar (1440 and 720x480) and failed save seen, no console errors. Order chosen: Keep both, View theirs, Use theirs, Keep mine. Red icon on failed saves and a lost folder, warning icon on every other bar. `docs/ux-flows.md` changed: the "Changed outside, unsaved edits" row and the list under the table.
- [x] 5. Findings 7, 14, 20 and 21, dialogs and settings: quote the bad character in the new-note error; dim behind dialogs; dialog titles stand apart from field labels (labels regular); "Choose folder" moves from the Settings footer to under the path, as "Change folder".
  Files: `ui/src/files/NewNote.svelte`, `problems.ts`, `ui/src/theme/Floating.svelte`, `ui/src/settings/Settings.svelte`
  Done: `npm test` -> 93 passed (1 failed first); `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge: quoted character, backdrop 20% light and 50% dark, menu not dimmed, "Change folder" under the path at 720x480, Esc closes New note and Settings and returns focus to the note, only the missing favicon in the console. `DESIGN.md` changed: new `ui-title` type line (15px, 600) and `backdrop` on the floating component line. `docs/ux-flows.md` changed: the sentence on a name that cannot be used.
- [x] 6. Findings 9, 12 and 15: hide "Links not counted yet" and its button until links are counted; working recent folders look clickable; show the folder name above the file list.
  Files: `ui/src/Main.svelte`, `ui/src/start/Start.svelte`, `ui/src/files/FileList.svelte`
  Done: `npm test` -> 93 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge: no margin, button or menu command (Ctrl+Shift+M does nothing), recent folders look like buttons and a missing one does not, folder name above the list and cut with an ellipsis at 720x480, only the missing favicon in the console. `Layout.svelte` keeps the margin, optional, for when links are counted. `docs/ux-flows.md` changed: the two "Links" rows of "States" and one sentence under the table. `DESIGN.md` changed: one sentence under Layout.
- [x] 7. Findings 16, 17 and 19: a "More tabs" button when tabs are scrolled out of view; status buttons without outlines, the open one still filled; active tab semibold (check that the shipped font has the weight).
  Files: `ui/src/tabs/Tabs.svelte`, `ui/src/status/Status.svelte`, `ui/src/layout/Layout.svelte`
  Done: `npm test` -> 93 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built; headless Edge at 720x480 and 360x240: "More tabs" opens by keyboard inside the window, Esc returns focus to it, choosing a tab shows it, an unsaved note is named "not saved" in the list, no button with one tab; Menu and Notes have no outline and are filled while open; active tab 600, and 600 text measures wider than 400 in the interface font (a Windows font, none is shipped for the interface); only the missing favicon in the console. Also changed: `Floating.svelte` opens below a button in the top half, `Menu.svelte` cuts long names and is no longer keyed by label, `Main.svelte` marks "Menu" as open. `DESIGN.md` changed: the `tab` line and a new `status-button` line. `docs/ux-flows.md` changed: one sentence under "Opening a note".

## Final review (2026-12-23)
Full diff read and the Review focus lines tried in headless Edge. One Important finding, fixed: at 360 x 240, a lost folder plus a failed save left the text 0px high. The text now keeps 96px and the area scrolls (`ui/src/Main.svelte`). `npm test` -> 93 passed; `npm run check` -> 0 errors, 0 warnings; `npm run build` -> built. Desktop app and screen reader not tried.

Minor, not fixed:
- A note that ends on the closing front-matter line, with no line break after it, opens with the caret on that line, so typing breaks the block. No caret position avoids this without adding a line.
- In a wide window nothing is labelled "Notes" (the list shows the folder's name), while the empty page says "Choose one in Notes".
- The tab and status "not saved" icons stay red during a conflict.
- "More tabs" does not mark the current tab.
- F6 reaches only the first of two problem bars; Tab reaches the second.

## Review focus
- Keyboard only: the menu, "More tabs" and the dialogs open, close and return focus.
- 720 x 480 and 200% zoom: the anchored menu and the folder name stay inside the window.
- A lost folder with a note open: the message is still in sight and typing is still kept.

## Found by the engine review, not part of this request
"Save again" in the close-tab dialog and the 10 s save during input-method typing: end of `docs/plans/2026-12-23-engine.md`. Fixed there.
