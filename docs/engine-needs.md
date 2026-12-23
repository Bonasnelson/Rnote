# RNotes: what the screens need from the engine

Input to the contract. Screens and states come from `docs/ux-flows.md`, behaviour from `docs/requirements/PRD.md`. Compared with the contract sketch in `docs/architecture/technical-architecture.md` (branch `part-a-engine`, commit 41916e3).

## By screen
| Screen or area | Needs from the engine | In the sketch |
|---|---|---|
| Start | open folder; error with reason | yes |
| File list | list notes and subfolders; list changed; rename, delete | yes |
| Tabs and note | read, save with base version, keep unsaved text; note changed, note deleted | yes, see 1 to 4 and 8 |
| Problem bars | save a copy; list and discard recovered text | yes, see 2 to 5 |
| Editor links | resolve targets, also for unsaved text; create | yes, see 11 and 12 |
| Margin lists | backlinks with line, outgoing links | yes, see 7 and 8 |
| Local graph | graph to depth 1 or 2 | yes, see 12 |
| Search | full-text search | yes, see 7, 11 and 12 |
| Quick switcher, completion | note names with folder | yes |
| New note | create; name errors | yes, see 6 |
| Rename and delete dialogs | previews with the number of linking notes, rename, delete | yes, see 6 to 8 |
| Status line | indexing state | partly, see 7 |
| Find bar, settings | nothing | |

## Missing from the first sketch (all now in the contract, `docs/architecture/technical-architecture.md`)
1. **Read result.** Text, version, and a read-only flag with its reason (unsupported encoding, read-only file). The sketch has "read-only" only as an error. Line endings: the editor works with `\n`, so the engine must restore the file's own style on save.
2. **Versions.** Save, create and save a copy return the new version. A conflict carries the version now on disk, so "Keep mine" replaces exactly what the user was warned about.
3. **Save again after an outside delete.** A way to write text to a path that must not exist, for example create with text. If the file has come back, it fails with "already exists".
4. **Save a copy.** The engine picks a free name ("X (my copy)", then "X (my copy 2)") and returns its path.
5. **Recovered text** carries path, text and base version, so a restore after an outside change shows the conflict bar instead of overwriting.
6. **Name errors** need a reason, not only a character: reserved names such as `CON`, a trailing dot or space, empty, too long. A rename that changes only letter case must be allowed.
7. **Index state.** A query for the current state (counting, ready, failed with reason), because an event sent before the interface listens is lost. Link queries and both previews answer "not counted yet" differently from zero. Search says whether results are incomplete.
8. **Events.** They arrive after the index is updated, so the margin can refresh from them (otherwise add "links changed"). The engine's own saves do not raise "note changed". "Note changed" carries the new version. The rename result gives the new path, the updated notes with new versions, and the failed notes with reasons.
9. **Interrupted rename.** An operation to read and dismiss the report that safety rule 5 promises on the next start.
10. **Rescan.** Safety rule 7 checks files when the window regains focus. The engine has no window, so it needs an operation the shell can call.
11. **Positions.** Search returns the line and the match range; backlinks return the line number. Columns are counted in UTF-16 code units, as the editor counts, not in Rust bytes.
12. **Sizes and missing targets.** A missing link resolves to the path that would be created. Graph nodes carry name, step (1 or 2) and a missing flag, and the answer holds all of them; the interface applies the limits of 10 and 30. Search takes a result limit and says whether there are more.

## Not the engine (Part B: session and shell)
- Recent folders, open tabs, cursor positions, window, theme, recent notes for the quick switcher. Their types stay with Part B, outside the engine contract.
- Folder picker, and opening `http`, `https` and `mailto` links in the browser. Each probably needs a Tauri plugin, to be agreed with the other dependencies in the shared base. Not checked yet.
- Holding the window close until the recovery copy is written.

Interface only: find and replace, undo, highlighting, zoom, jumping to a heading, filtering note names, reordering tabs.

## Design gaps found while listing
Decided by the owner on 2026-12-23; now in `docs/ux-flows.md`.

| Gap | Decision |
|---|---|
| No state for a read-only note | A bar: "Read only. <reason>." |
| No place to report a rename stopped by a crash | It is finished at the next start; a dialog names the notes not updated |
| Ctrl+N does not say which folder | The current note's folder, otherwise the top folder, shown in the box |
| With 2 steps, "12 more in the lists below" is untrue | "12 more not drawn" |
| "Save a copy" also fails when the folder cannot be written | Keep the recovery copy, say so, offer "Copy all text"; writing outside the folder stays forbidden |
