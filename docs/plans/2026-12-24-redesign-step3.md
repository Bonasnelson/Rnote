# Plan: redesign step 3, note cards
Spec: docs/specs/2026-12-23-redesign.md (step 3)

## Choices made here (correct any before "go")
- The sidebar (220px) holds "All notes" and your folders. A new 300px column beside it holds one card per note, newest first. Notes no longer appear in the tree.
- Sidebar and cards open and close together, as one panel. It docks from 1000px (today 900px), so the note keeps 480px. With no folder open there is no card column.
- A card shows the file name, the date (the time for today) and two lines of plain text from the start of the note.
- The title above the note is the file name, 21px bold, fixed above the text and not editable (renaming comes with link updates).
- Card look, new in `DESIGN.md`: column on `panel`; card on `surface`, 1px `border`, 4px radius, 88px high, 8px apart; current card `wash` with an accent title; keyboard focus 2px accent outline.
- `list_entries` gives notes one optional field, `modified` (milliseconds). A new command, `excerpts`, gives the card text for the paths asked: the cards on screen. (Changed 2026-12-24: reading every note while listing took 420 ms for 5,000.)
- "No notes yet." is the card list's empty state; "Create" and the page's "New note" are the offer.

## Tasks
- [x] 1. A test run can use its own data folder: in debug builds only, `RNOTES_DATA_DIR` replaces `%APPDATA%\RNotes` and `%LOCALAPPDATA%\RNotes`
  Files: `src-tauri/src/session/mod.rs`, `src-tauri/src/commands/mod.rs`
  Test: the variable set gives that folder; unset or empty gives the usual one
  Verify: `cargo test -q` -> pass; `npm run tauri dev` with the variable opens with no folder and no tabs; there, an unsaved tab and the theme setting survive a restart (also closes task 4 of step 2)
  Done: `cargo test -q -p rnotes` -> 8 passed; clippy exit clean; desktop window started empty on a test folder, unsaved text and Dark survived close and reopen
- [x] 2. The engine sends `modified` and `excerpt`
  Files: `crates/engine/src/contract.rs`, `crates/engine/src/folder.rs`, `contract/types/Entry.ts`, `contract/scenarios/list-skips-hidden.json`, both scenario runners, `ui/src/engine/fake.ts`
  Test: excerpt skips front matter and line marks, stops at 160 characters, reads only the first 2 KB; empty or non-UTF-8 note gives an empty excerpt; an online-only cloud file is listed without being read; unchanged files are not read again (cache by size and time)
  Verify: `UPDATE_CONTRACT=1 cargo test -q`, then `cargo test -q` and `npm test` -> pass
  Done: `UPDATE_CONTRACT=1 cargo test -q` -> engine 37, shell 8, crash 3 passed; `npm test` -> 126 passed; `npm run check` -> 0 errors
- [x] 3. Measure listing 5,000 notes
  Files: `crates/engine/src/folder.rs` (ignored test, like the other measurements), `docs/architecture/technical-architecture.md`
  Test: prints the first and second listing times
  Verify: `cargo test -q --release -p rnotes-engine listing_5000 -- --ignored --nocapture` -> first listing under 200 ms (start is 1282 ms of a 1500 ms budget). Over that: stop and show the numbers before going on
  Result, 2026-12-24: over the limit. First listing 401 to 445 ms (5 runs), second 9 ms, names only 8 ms. Decided: card text is read only for the cards on screen (task 3b).
- [x] 3b. Card text on request
  Files: `crates/engine/src/contract.rs`, `folder.rs`, `engine.rs`, `src-tauri/src/commands/mod.rs`, `contract/types/`, `contract/scenarios/`, `ui/src/engine/fake.ts`
  Test: one text for each path, in order; a missing, outside or online-only file gives an empty text without an error; the list reads no file
  Verify: `UPDATE_CONTRACT=1 cargo test -q`, `npm test` -> pass; `listing_5000` -> first listing under 200 ms, a screen of card text under 50 ms
  Done: `UPDATE_CONTRACT=1 cargo test -q` -> engine 37, shell 8, contract 3 passed; `npm test` -> 127 passed; first listing 8 to 9 ms, 30 card texts 8 to 9 ms
- [x] 4. Card and folder rows as plain logic
  Files: `ui/src/files/cards.ts` (new), `ui/src/files/tree.ts`, `ui/src/files/files.test.ts`
  Test: "All notes" holds every note, newest first, ties by name; a folder holds its notes and those below; folder rows start with "All notes" and hide folders without notes; date label is a time for today, day and month this year, with the year before that; card text is asked only for shown cards that have none or whose `modified` changed
  Verify: `npx vitest run ui/src/files` -> pass
  Done: `npx vitest run ui/src/files` -> 13 passed
- [x] 5. Folder tree and card column
  Files: `ui/src/files/FolderTree.svelte` (replaces `FileList.svelte`), `ui/src/files/NoteCards.svelte` (new), `ui/src/files/Sidebar.svelte`, `ui/src/layout/Layout.svelte`, `ui/src/layout/panels.ts`, `ui/src/keys.ts`, `ui/src/Main.svelte`, `DESIGN.md`
  Test: panels dock from 1000px; F6 reaches the cards; arrows, Home, End and Enter work on cards, and only visible cards are drawn
  Verify: `npm test`, `npm run check` -> pass; browser 1440x900, 720x480, 360x640, both themes
  Done: `npm test` -> 132 passed; `npm run check` -> 0 errors; browser both themes at all three sizes, F6 and Enter work, 19 of 5,000 cards drawn
- [x] 6. Cards stay current
  Files: `ui/src/Main.svelte`, `ui/src/save/saver.ts`, `ui/src/files/library.ts`, `ui/src/files/cards.ts`
  Test: a saved or outside-changed note refreshes the list, at most once every 2 seconds; a new saved note is selected, switching to "All notes" if the folder shown does not hold it; a selected folder that disappears falls back to "All notes"
  Verify: `npm test` -> pass
  Done: `npm test` -> 135 passed; `npm run check` -> 0 errors; in the browser a typed or outside-changed note moved to the top with its text, an emptied folder gave "All notes"
- [x] 7. Title above the note
  Files: `ui/src/Main.svelte`, `ui/src/editor/theme.ts`, `DESIGN.md`
  Test: none: markup and styling (checked in the browser)
  Verify: the title aligns with the text at 72px, a long one is cut with a tooltip, an untitled note shows "Untitled"
  Done: in the browser title and text start at the same point at 1440, 720 and zoomed in; a long name is cut with a tooltip; `npm run check` -> 0 errors
- [x] 8. Whole check
  Files: `docs/ux-flows.md`, `docs/requirements/PRD.md`
  Test: the whole suite
  Verify: `cargo test -q`, `cargo clippy -q --all-targets -- -D warnings`, `cargo fmt --check`, `npm test`, `npm run check`, `npm run build` -> pass; 5,000 cards scroll smoothly; desktop window with `RNOTES_DATA_DIR`; start time measured again under 1.5 s
  Done: `cargo test -q` -> 8, 37, 3 passed (4 ignored); `cargo fmt --check` clean; clippy only the three unused-dependency warnings; `npm test` -> 135 passed; `npm run check` -> 0 errors; `npm run build` built; desktop window with 5,000 notes; start 667 to 1161 ms (5 runs, not after a reboot)

## Review focus
- A folder in OneDrive with online-only notes -> listing them downloads nothing; tested in task 2
- A huge, empty, binary or front-matter-only note -> listed, with a short or empty excerpt; tested in task 2
- Typing in a note -> its card moves to the top without losing the selection or jumping the scroll; tested in task 6
- The shown folder is deleted or renamed outside -> the cards fall back to "All notes"; tested in task 6
- A very long note name without spaces -> cut with an ellipsis, full name in a tooltip; tested in task 5
