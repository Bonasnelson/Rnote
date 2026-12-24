# RNotes: technical architecture

Status: approved by the owner, 2026-12-23. Measured results are next to the targets; search and graph are not built, so their targets are unmeasured. Decisions are in `docs/decisions.md`; user requirements are in `docs/requirements/PRD.md`.

## Stack
**Proposed: Tauri 2 with CodeMirror 6.** A Rust engine does all file, index and search work. The interface is TypeScript and CSS in the WebView2 runtime that Windows 11 includes.

| | Tauri 2 + CodeMirror 6 | All Rust (egui) | Native Win32 (Direct2D, DirectWrite) |
|---|---|---|---|
| Editor | Mature editor component | Basic text widget with custom layout | Written from scratch |
| Hanging marks, mixed fonts | CSS and decorations; tried, works | Mixed spans possible; hanging marks are custom work | Full control, all custom |
| Screen reader, IME | Claimed by CodeMirror, provided by the browser engine | Reported working through AccessKit | Built by hand |
| Startup and memory | Weakest of the three (a browser engine) | Light | Lightest |
| Effort and upkeep | Low to medium; two languages | Medium to high | Very high |
| Written in Rust | Engine only | All | All |

- **Why Tauri:** the editor is the product, and the approved design (hanging marks, serif text with larger headings, dashed links, a graph beside the text) is ordinary work in CSS.
- **Main trade-off:** the interface is not Rust, and a webview costs startup time and memory.
- **What would change the answer:** the experiment below misses its limits, or an all-Rust interface matters more to the owner than editor quality. Then egui is the next choice.
- **Rejected:** Iced (accessibility missing or unfinished), GPUI (no built-in text input), Floem (reported IME and accessibility problems), Xilem (partial accessibility, CJK input problem), WinUI 3 from Rust (experimental). These come from secondary surveys and were not tried.

### Versions and licences (registries, 2026-12-23)
| Part | Use | Version | Licence |
|---|---|---|---|
| Rust | installed toolchain | 1.100.1 | |
| tauri, tauri-build | app shell (not the 3.0 alpha) | 2.13.1, 2.8.1 | MIT or Apache-2.0 |
| CodeMirror view, lang-markdown | editor | 6.44.4, 6.5.3 | MIT |
| Svelte, Vite | interface (Part B may object) | 5.63.0, 8.4.5 | MIT |
| rusqlite (`bundled`, includes FTS5) | index and search | 0.44.0 | MIT |
| pulldown-cmark | finding code, where links are ignored; `[[…]]` is scanned by our own code | 0.13.6 | MIT |
| notify | outside changes | 9.0.1 | CC0-1.0 |
| trash, pinned `=5.4.2` | Recycle Bin | 5.4.2 | MIT |
| ts-rs | TypeScript types from the Rust contract | 12.0.1 | MIT |
| serde, serde_json | contract data, session file | 1.0.230, 1.0.157 | MIT or Apache-2.0 |
| sha2 | note versions (content hash) | 0.11.3 | MIT or Apache-2.0 |
| windows | `ReplaceFileW` and file attributes | 0.101.0 | MIT or Apache-2.0 |
| webview2-com | switch off webview shortcuts; take the version Tauri uses | 0.39.1 | MIT |
| tauri-plugin-single-instance | one app instance | 2.5.5 | MIT or Apache-2.0 |
| tauri-plugin-dialog, npm `@tauri-apps/plugin-dialog` | folder picker | 2.9.0 | MIT or Apache-2.0 |
| tauri-plugin-opener, npm `@tauri-apps/plugin-opener` | open outside links | 2.7.3 | MIT or Apache-2.0 |
| `@tauri-apps/api`, `@tauri-apps/cli` | calls and build | 2.13.0, 2.13.1 | MIT or Apache-2.0 |
| `@codemirror/state`, `commands`, `search`, `autocomplete`, `language`; `@lezer/highlight` | editor, find, completion, highlighting | 6.7.6, 6.11.2, 6.7.3, 6.20.4, 6.13.1, 1.2.5 | MIT |
| typescript, vitest, `@sveltejs/vite-plugin-svelte`, svelte-check | interface build, tests and type check | 6.0.3, 5.1.2, 7.4.0, 4.8.2 | Apache-2.0, MIT, MIT, MIT |
| windows-core | reach the WebView2 settings interface; the version webview2-com is built on | 0.62 | MIT or Apache-2.0 |
| `@fontsource/source-serif-4`, `@fluentui/svg-icons` | shipped font and icons | 5.3.2, 1.1.348 | OFL-1.1, MIT |

Tauri advisories GHSA-w28w-mhc8-qvjv and GHSA-7gmj-67g7-phm9 are fixed from 2.11.6, so 2.13.1 is not affected. `tauri-specta` is not used because it is still a release candidate. The Tauri plugins also have 3.0 alphas; use the 2.x versions listed. The whole set was built together on 2026-12-23. TypeScript 7.1.2 was not used: svelte-check supports it only experimentally and needs an extra content mapper package, so the project stays on TypeScript 6.

**Recycle Bin library:** `trash` 5.4.2 is its final release and the repository is archived. It is still used because its Windows code recycles only and fails where an item cannot be recycled, instead of deleting it permanently. It sits behind one function, so it can be replaced.

## Components
```
crates/engine/          files, parsing, index, search, links, graph data (no Tauri)   Part A
src-tauri/src/commands  thin adapter: contract calls to engine                        Part A
src-tauri/src/session   settings, open tabs, window, recent folders                   Part B
ui/                     interface, editor, fake engine for tests and browser QA       Part B
contract/               generated TypeScript types and JSON test scenarios            shared
```
One process plus the WebView2 processes. No server and no network access in the MVP. Only one instance runs; a second start focuses the first window.

The shared base creates `src-tauri` (`Cargo.toml`, entry point, command registration, configuration, capabilities) with both modules stubbed. Those files belong to neither part; later changes go through a change request.

## Data
| Data | Where | Rule |
|---|---|---|
| Notes | the chosen folder, `.md` | The truth. Only the app's explicit operations change them. |
| Index | `%LOCALAPPDATA%\RNotes\<folder id>\index\` | SQLite: notes, links, tags, full text. Rebuilt if missing, damaged, from an older version, or on request. |
| Recovery copies | `%LOCALAPPDATA%\RNotes\<folder id>\recovery\` | Each records the folder path. Removed only after a successful save or the user's choice. |
| Rename plan | `%LOCALAPPDATA%\RNotes\<folder id>\` | Removed when the rename is complete. |
| Settings, session | `%APPDATA%\RNotes\` | Holds the colour of each tag, by lowercased name. Losing them loses no text. |

A note is identified by its path relative to the folder, and the folder by an ID made from its canonical path, so two folders never share data. Names compare without case, as Windows does.

Hidden folders and files and those starting with a dot (`.obsidian`, `.trash`, `.git`) are skipped, and junctions and symbolic links are not followed: not listed, indexed, watched or changed. Other reparse points, such as OneDrive placeholders, are judged by where they resolve.

### Rules that protect text
1. **Safe write:** write a temporary file in the same folder, flush it, then call `ReplaceFileW` with a backup name (it keeps file attributes and permissions). Temporary and backup names start with a dot. On failure, restore from the backup. On success, hash the backup: if it is not the base version, another program wrote in between, so keep it as "X (their copy)" and report a conflict. Retry briefly if a program holds the file. At start, a leftover backup or temporary file is restored if the note is missing; a leftover backup of an existing note is kept as "X (recovered copy)"; a leftover temporary file of an existing note is removed.
2. **No silent overwrite:** a save names the version it is based on (content hash). If the file differs, it is refused as a conflict. A save to a path that no longer exists fails; only an explicit create brings a note back.
3. **Order:** the interface numbers each edit. A save removes recovery text only up to the number it saved, an older write is ignored, the interface has one save in flight per note, and the engine serialises writes.
4. **Recovery:** the interface hands the engine the unsaved text about every 300 ms while typing, one pending write per note. Recovery copies are written like notes (rule 1). Target: at most 1 second of typing lost. Power-cut safety is a design intent and is not tested.
5. **Do not change what was not edited:** an unedited note is never rewritten. A UTF-8 byte order mark and UTF-16 with a byte order mark are preserved. Lines before and after the edited stretch keep their own line ending; lines inside it get the note's most common one. Other encodings open read-only with the reason.
6. **Rename:** refused while an affected note is unsaved or in conflict. The interface saves affected notes first and blocks typing in them until the rename ends. The engine records the plan, renames, then updates each linking note with rules 1 and 2, reporting progress. Changed open notes are re-read. An interrupted rename is finished at the next start, with the same version checks; failures are named.
7. **Delete:** unsaved text is saved first, and a failed or conflicting save stops the delete. Recycle Bin only; if an item cannot be recycled, nothing is deleted. A late save cannot recreate the file (rule 2), and the recovery copy is dropped.
8. **Outside changes:** the engine acts only when a file has stayed unchanged for a short time (about 500 ms), so half-written files and delete-and-rename saves are not read as content or deletion. If the notes folder cannot be reached, that is its own state and no note counts as deleted. A note deleted outside gets a recovery copy. The watcher can miss events, so changed files are also found by size and time when the folder opens and the window regains focus.

### Link rules (our rules; Obsidian's exact behaviour was not verified)
| Written | Meaning |
|---|---|
| `[[name]]`, `[[name\|alias]]`, `[[name#heading]]`, `[[folder/name]]` | link to a note; `\|` inside a table means the same as `|` |
| `[[name.md]]` | same as `[[name]]` |
| `[[#heading]]` | heading in this note |
| `[[name#^block]]` | opens the note at the top; block references are not supported |
| `![[name]]` | a link if it names a note (nothing is embedded); with another file extension it is an attachment: never a missing note, never created |
| `[text](note.md)` | Ctrl+Enter opens it; not in backlinks or the graph, not updated on rename |

Paths are relative to the notes folder, use `/`, and match without case. `[[/name]]` is the note in the top folder. A backlink quotes the line with the link, or a stretch of a long line around it. A bare name matches without case; if several notes match, the one in the linking note's folder wins, then the shortest path, then alphabetical order. When a bare name would not reach the intended note, completion and rename write the folder path. A rename also rewrites links that it would otherwise retarget, and the preview counts them. Links inside code are ignored. New names may not contain `# [ ] ^ |` or characters Windows forbids. The editor and the engine are tested against the same sample notes.

### Tag rules
The tags of a note are the `tags` entry of its front matter: `[a, b]`, a `- a` list, or one bare name, with or without quotes. Any other form is not read and never rewritten. The engine only reads them, into the index. The interface edits the text as one undo step and changes the `tags` entry only. `crates/engine/src/tags.rs` and `ui/src/engine/tags.ts` are held to the same answers by `contract/scenarios/tags.json`. Names match without case.

### Search rules
Every word typed must appear in the note, also inside a longer word; text in double quotes is one phrase. Case and accents are ignored. Punctuation counts, so `c++` finds "c++". No other query syntax: each part is passed to SQLite as a quoted string with inner quotes doubled. Planned index: the FTS5 `trigram` tokenizer with `remove_diacritics` (<https://sqlite.org/fts5.html>; bundled SQLite is 3.55.0); words shorter than 3 characters do not match there, so they are checked by scanning. Size and speed are measured in phase 3. The engine finds the matching line and range in the note's text.

## Contract (sketch; fixed in the shared base)
Screen-by-screen needs: `docs/engine-needs.md`.

| Group | Operations and results |
|---|---|
| Folder | open folder; list notes and subfolders; rescan (called when the window regains focus); "folder unavailable" state; recovery text waiting for folders that cannot be opened |
| Read | text with `\n` line ends, version, read-only flag with reason; the first lines of named notes as plain text, for their cards |
| Write | save with base version and edit number, returns the new version; a conflict carries the version on disk. Create with optional text, making missing folders (fails if the file exists, so it also covers saving again after an outside delete). Save a copy picks a free name and returns it. |
| Recovery | keep unsaved text with its edit number; list (path, text, base version) and discard |
| Change | rename preview (notes that will change) and rename (case-only rename allowed; progress; result gives the new path, changed notes to re-read, failures with reasons); delete preview and delete; read and dismiss the report of a rename finished at start |
| Links | resolve targets, also for unsaved text (a missing one gives the path it would create); backlinks with line; outgoing links; graph to depth 1 or 2 with name, step and missing flag |
| Find | tags of every tagged note; note names; full-text search with a limit, a "more" flag, line and match range |
| Index | state query: counting, ready, or failed with reason; rebuild. Link queries, resolve and previews answer "not counted yet" differently from zero or missing; search says when results are incomplete. Note names come from the file list, so they are known while counting. |
| Events | note changed (with version), note deleted or moved, list changed, folder unavailable, indexing progress, rename progress. Sent after the index is updated; the app's own saves, renames and deletes raise no "changed" or "deleted". |

The shared base fixes this as typed signatures with JSON scenario files (a starting folder, calls, expected results) that both the engine and the fake engine run. Commands run off the window's main thread.

The engine restores line endings on save. Columns are counted in UTF-16 code units, as the editor counts. The interface applies the graph's drawing limits.

Errors are named values: not found, conflict, already exists, invalid name (with the reason: character, reserved name such as `CON`, trailing dot or space, empty, too long), read-only, disk full, Recycle Bin unavailable, outside the folder, other (with the system message).

Not part of the engine contract (Part B's shell): recent folders, tabs, cursor, window, theme, recent notes, folder picker, opening outside links, and holding the window open until the recovery copy is written. The picker and link opening use the Tauri plugins listed above.

## Security
- Note text is untrusted. The MVP shows source only and never renders note content as HTML.
- Strict content security policy, no remote content, fonts shipped with the app.
- The interface gets the app's own commands only: no file system or shell permission. The engine rejects any path that resolves outside the opened folder, including through links and junctions.
- Ctrl+click opens only `http`, `https` and `mailto` outside links, in the default browser.
- Logs hold no note text.
- WebView2's built-in shortcuts (print, find, zoom, reload) must be switched off or handled, or they collide with the app's keys.

## Technical requirements and targets (proposed)
Sample: 5,000 notes, about 25 MB, on the development PC. Results are for the app at the end of phase 1; details under "Phase 1 measurements".

| Measure | Target | Result, 2026-12-23 |
|---|---|---|
| Cold start to typing | under 1.5 s | Met: 1.28 s until the restored note is on screen, 3 minutes after a reboot (1 run). Warm: 0.89 to 1.13 s (5 runs) |
| First index | under 10 s, window usable meanwhile | Missed when the files are not cached: 51 s in the app. Met once cached: 8 s. Commands answered within 26 ms meanwhile (2026-12-24, below) |
| Search | under 100 ms | Not measured: there is no search yet |
| Open a 1 MB note | under 200 ms, typing without visible lag | Met: opens in 34 to 39 ms; a keystroke reaches the screen in 4 ms (median), 9 ms (95th percentile) |
| Memory, all processes | under 250 MB | **Missed with a 5 MB note:** 242 to 257 MB just after typing in it. Met otherwise: 130 to 160 MB idle, 202 to 206 MB after typing in a 1 MB note |
| Installer | under 15 MB | Met: 2.9 MB |
| Crash during save, repeated 1,000 times | every file is the old or the new text, never a mix | Met: 1,000 killed saves and 1,000 killed recovery writes, no mix (`crates/engine/tests/crash.rs`); a power cut is not tried |

Also measured in phase 0: a cold start after a reboot, and recovery writes while typing in 1 MB and 5 MB notes. Supported: Windows 11; Windows 10 is not tested.

Tests: engine unit and integration tests, the crash test, a kill-while-typing test, a check that no note is ever missing after a kill, delete with the Recycle Bin disabled, with a file too large for it, on a USB drive and on a network share, a OneDrive folder, a generated large folder, contract tests shared with the fake engine, and interface tests by Part B.

## Experiment, 2026-12-23
A throwaway app outside the repository: Tauri 2.13.1, CodeMirror 6.44.4, hanging marks, Source Serif 4, release build, generated notes. Measured on the development PC.

| Question | Result at 100% and 200% scaling |
|---|---|
| Caret with hanging marks | No mismatch between position and screen coordinates; mouse clicks, arrows, Home and typing at line start behaved. Text edges align, wrapped lines included. |
| Warm start to editor | 0.58 to 0.70 s. First start with a new webview profile: 1.4 s. |
| Memory, private working set, all processes | 95 to 150 MB; 210 to 230 MB with a 5 MB note |
| 1 MB note | opens in 40 ms; a keystroke costs 4 ms (median) |
| 5 MB note | opens in 90 ms; a keystroke costs 16 ms (median), 25 ms (95th percentile) |
| Executable | 3.4 MB |
| Webview shortcuts | Switched off through `ICoreWebView2Settings3`; the setting read back as off |

**Not covered:** IME input, a screen reader, shortcuts pressed on a real keyboard, a start after a reboot, the installer (not built), the Windows scaling setting itself (200% was forced on the webview) and everything on the engine side. The real app will be larger than this bare editor.

**For the build:** the editor's default theme overrides line padding and font unless the app's selectors are more specific.

## Phase 0 measurements, 2026-12-23
On the development PC, with the empty app.

| Question | Result |
|---|---|
| Installer | 1.85 MB |
| Warm start to first paint (5 runs) | 0.60 to 0.65 s |
| Cold start after a reboot | not measured in this phase; measured with the phase 1 app (see the targets table) |
| Flushed write and `ReplaceFileW`, 1 MB (50 runs, SSD with the user profile) | median 14 ms, 95th percentile 15 ms |
| The same, 5 MB | median 18 ms, 95th percentile 21 ms |

The write times fit a recovery copy about every 300 ms. Typing with those writes is measured below; antivirus or a sync tool holding the file is not.

## Phase 1 measurements, 2026-12-23
Release build on the development PC (Windows 11), on a generated folder of 5,000 notes (25 MB) plus one note of 1 MB and one of 5 MB. Keys were sent through the webview's debugging port, 150 at 10 a second, not from a real keyboard. Memory is the private working set of the app and its webview processes (7 in all). "Lost" is the age of the oldest typed character found neither in the file nor in a recovery copy after the process was force killed while typing. The scripts are kept outside the repository.

Typing, 3 runs for each note:

| Note | Keystroke to next frame: median, 95th percentile, worst | Tasks over 50 ms | Lost on a kill | Memory idle, then after typing |
|---|---|---|---|---|
| 2 KB | 3 to 4, 5 to 6, 20 ms | none | 1 character, 284 to 297 ms | 130 to 133, 135 to 137 MB |
| 1 MB | 3 to 4, 8 to 9, 19 ms | none | at most 1 character, up to 274 ms | 138 to 142, 202 to 206 MB |
| 5 MB | 3 to 4, 9 to 19, 54 ms | 2 in one run, up to 65 ms | 1 to 2 characters, up to 425 ms | 156 to 160, 242 to 257 MB |

The target of at most 1 second of typing lost (rule 4) is met in these 9 kills. Opening from the file list, 3 runs: 1 MB in 34 to 39 ms, 5 MB in 92 to 107 ms.

## Listing with card text, 2026-12-24
5,000 generated notes of about 5 KB in 50 folders, release build, engine only (`listing_5000`). The files had just been written, so a listing after a restart is likely slower.

| Listing | Time |
|---|---|
| Names only | 8 ms |
| First, reading the start of every note | 401 to 445 ms (5 runs), over the 200 ms limit |
| Second, from the cache | 9 ms |

Since then the list reads no file and card text is asked for the cards on screen. Three runs: first listing 8 to 9 ms, second 7 ms, card text of 30 notes 8 to 9 ms.

Start with the cards, same 5,000 notes: 667 to 1161 ms until the restored note is on screen (5 runs, not after a reboot; optimised build with the test data folder switched on).

## Operations
Local builds with the MSVC tools (installed). No hosting, telemetry or running cost. The installer is unsigned, so Windows SmartScreen will warn. Updates are manual. The user's backup is their own copy of the notes folder.

## Sources (read 2026-12-23)
- CodeMirror: <https://codemirror.net/>
- Tauri: <https://v2.tauri.app/start/prerequisites/>, <https://v2.tauri.app/security/capabilities/>, <https://github.com/tauri-apps/tauri/security/advisories>
- trash: <https://github.com/Byron/trash-rs>, <https://github.com/Byron/trash-rs/pull/168>
- Rust interface surveys: <https://blog.wybxc.cc/blog/rust-gui-survey-2026/>, <https://github.com/GoldStrikeArch/rust-gui-desktop-ecosystem-state>
- Hanging indent in CodeMirror: <https://discuss.codemirror.net/t/making-codemirror-6-respect-indent-for-wrapped-lines/2881>

## Indexing, 2026-12-24
5,000 generated notes of about 5 KB in 50 folders with two links each, release build, engine only (`indexing_5000`), 3 runs. The files had just been written, so a first index after a restart is likely slower.

| Step | Time |
|---|---|
| Open the folder, no index yet | 55 to 65 ms |
| First index, in turns | 2.8 s; longest turn 38 to 48 ms |
| Open the folder again (nothing to read) | 21 to 23 ms |
| Links to one note | 3 ms |

In the desktop app (release build with a test data folder, 5,000 notes on another drive than the app data, plus a 1 MB and a 5 MB note), counted from the note being on screen: the first index took 51 s when most files had not been read before and 8 s when they had. Commands answered in 17 ms (median) and 26 ms at most meanwhile.
