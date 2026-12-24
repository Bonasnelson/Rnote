# Plan: untitled notes, folder asked at save
Spec: `docs/specs/2026-12-23-untitled-notes.md`

Tasks 1 to 3 are independent of the formatting toolbar. Tasks 4 to 6 edit the same files as the toolbar and start after it is committed.

Shared shape, in `ui/src/start/shell.ts`:

    type Draft = { id: number; text: string; cursor: number };
    Shell.loadDrafts(): Promise<Draft[]>
    Shell.saveDrafts(drafts: Draft[]): Promise<void>
    Shell.pickSave(folder: string | null): Promise<string | null>

- [x] 1. Drafts file in the desktop shell
  Files: `src-tauri/src/session/drafts.rs`, `src-tauri/src/session/drafts_tests.rs`, `src-tauri/src/session/mod.rs`
  Change: `session_load_drafts` and `session_save_drafts` keep `%APPDATA%\RNotes\drafts.json`. The file is written beside itself, flushed to disk and renamed over. A file that cannot be read as drafts is renamed aside, never overwritten.
  Test: `drafts_come_back_after_a_restart`, `a_damaged_drafts_file_is_set_aside`, `no_drafts_file_gives_no_drafts`.
  Verify: `cargo test -q -p rnotes drafts` -> all pass
  Done: `cargo test -q -p rnotes` -> 7 passed; clippy and fmt clean

- [x] 2. Shell calls and the Save as box
  Files: `ui/src/start/shell.ts`, `ui/src/start/tauri.ts`, `ui/src/start/shell.test.ts`, `src-tauri/capabilities/main.json`
  Change: the three calls above, in the fake and the real shell. `pickSave` opens the Windows "Save as" box with a Markdown filter, offering `Untitled.md` in the given folder. Adds `dialog:allow-save`.
  Test: `drafts_are_kept`; the fake's `pickSave` returns what the test sets.
  Verify: `npx vitest run ui/src/start/shell.test.ts` and `cargo build -q -p rnotes` -> pass
  Done: `npx vitest run ui/src/start/shell.test.ts` -> 4 passed; `cargo build -q -p rnotes` -> exit 0; `npm run check` -> 0 errors

- [x] 3. Draft logic
  Files: `ui/src/drafts/drafts.ts`, `ui/src/drafts/drafts.test.ts`
  Change: `createDrafts(shell)` with `load`, `add`, `edit`, `drop`, `list`, `flush`; writes start 300 ms after an edit and one at a time. `saveTarget(open, picked)` gives `{ folder, path }`: a place inside the open folder keeps that folder, anything else opens the parent, and a name not ending in `.md` gets it. `draftName(id)` gives "Untitled", "Untitled 2".
  Test: `edits_are_written_within_a_second`, `flush_writes_at_once`, `a_dropped_draft_is_gone`, `a_failed_write_keeps_the_text_and_retries`, `save_target_stays_in_the_open_folder`, `save_target_opens_another_folder`, `save_target_ends_in_md`.
  Verify: `npx vitest run ui/src/drafts` -> all pass
  Done: `npx vitest run drafts` -> 9 passed; `npm run check` -> 210 files, 0 errors

- [x] 4. Open without a folder
  Files: `ui/src/App.svelte`, `ui/src/Main.svelte`, `ui/src/tabs/tabs.ts`, `ui/src/files/library.ts`, `ui/src/files/FileList.svelte`, `ui/src/start/Start.svelte` (becomes `ui/src/files/NoFolder.svelte`), `ui/src/files/NewNote.svelte` (removed, with `newNotePath` and its test)
  Change: the app always shows the main window. A draft tab has the id `|<number>`. Ctrl+N and "New note" add one. One is made when there is nothing to show. Drafts and tabs come back also when the folder cannot be read. With no folder, the left panel holds "Open folder", the recent folders and their notices.
  Test: `no_folder_is_not_an_error` (library), `draft_tabs_are_named_untitled` (labels).
  Verify: `npm test` and `npm run check` -> pass; in the browser: start with no folder, type, reload, text is back.
  Done: `npm test` -> 123 passed; `npm run check` -> 209 files, 0 errors; browser: no folder, typed, reloaded, text back

- [x] 5. Save and close a draft
  Files: `ui/src/Main.svelte`, `ui/src/App.svelte`, `ui/src/dialogs/leave.ts`, `ui/src/dialogs/leave.test.ts`, `ui/src/status/Status.svelte`
  Change: Ctrl+S on a draft asks where. For another folder the old window part is closed first, then the note is created in the new one. The draft is dropped only after the note is on disk. A second Ctrl+S while the box is open does nothing. Closing a draft tab with text asks "Save", "Don't save" or "Cancel". Closing the window writes drafts and asks nothing. The status line says "Not saved yet".
  Test: `closing_a_draft_with_text_asks`, `an_empty_draft_closes_silently`, `an_existing_name_keeps_the_draft`.
  Verify: `npm test` and `npm run check` -> pass; in the browser: save, cancel, existing name, close with text.
  Done: `npm test` -> 126 passed; `npm run check` -> 209 files, 0 errors; browser: save, cancel, existing name, close with text, Ctrl+S twice (one box). `an_existing_name_keeps_the_draft` is in `drafts/drafts.test.ts`.

- [x] 6. Documents and the real app
  Files: `docs/requirements/PRD.md`, `docs/ux-flows.md`, `DESIGN.md`
  Change: the Start screen and the name box are replaced by the behaviour above.
  Test: none: documents.
  Verify: `npm test`, `npm run check`, `npm run build`, `cargo test -q`, `cargo clippy -q --all-targets -- -D warnings`, `cargo fmt --check` -> pass; in the desktop app: type, end the process, start again, the text is back; save it and read the file.
  Done: `npm test` -> 126 passed; `npm run check` -> 0 errors; `npm run build` ok; `cargo test -q` -> 44 passed; clippy and fmt exit 0; desktop app: typed, process ended, text back, saved with the Windows box, file read.

## Review focus
- Saving into a subfolder of the open folder -> the open folder stays and the note appears under it; tested in task 3.
- A name typed without `.md`, or ending in `.txt` -> the file ends in `.md` and is listed; tested in task 3.
- Ctrl+S pressed twice -> one box, one file; tried in task 5.
- A damaged drafts file -> set aside, never written over; tested in task 1.
- The window closed right after typing -> the last words are there next time; tested in task 3 (`flush`).
