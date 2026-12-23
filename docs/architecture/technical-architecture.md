# RNotes: technical architecture

Status: proposed for Gate 3, 2026-12-23. Only the editor experiment below has been measured. Decisions are in `docs/decisions.md`; user requirements are in `docs/requirements/PRD.md`.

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
| pulldown-cmark (`ENABLE_WIKILINKS`) | link parsing | 0.13.6 | MIT |
| notify | outside changes | 9.0.1 | CC0-1.0 |
| trash, pinned `=5.4.2` | Recycle Bin | 5.4.2 | MIT |
| ts-rs | TypeScript types from the Rust contract | 12.0.1 | MIT |

Tauri advisories GHSA-w28w-mhc8-qvjv and GHSA-7gmj-67g7-phm9 are fixed from 2.11.6, so 2.13.1 is not affected. `tauri-specta` is not used because it is still a release candidate.

**Recycle Bin library:** `trash` 5.4.2 is its final release and the repository is archived. It is still used because its Windows code recycles only and fails where an item cannot be recycled, instead of deleting it permanently. It sits behind one function, so it can be replaced.

## Components
```
crates/engine/          files, parsing, index, search, links, graph data (no Tauri)   Part A
src-tauri/src/commands  thin adapter: contract calls to engine                        Part A
src-tauri/src/session   settings, open tabs, window, recent folders                   Part B
ui/                     interface, editor, fake engine for tests and browser QA       Part B
contract/               generated TypeScript types                                    shared
```
One process plus the WebView2 processes. No server and no network access in the MVP.

## Data
| Data | Where | Rule |
|---|---|---|
| Notes | the chosen folder, `.md` | The truth. Only the app's explicit operations change them. |
| Index | `%LOCALAPPDATA%\RNotes\index\` | SQLite: notes, links, full text. Rebuilt if missing, damaged or from an older version. |
| Recovery copies | `%LOCALAPPDATA%\RNotes\recovery\` | Removed only after a successful save or the user's choice. |
| Settings, session | `%APPDATA%\RNotes\` | Losing them loses no text. |

A note is identified by its path relative to the folder. Names compare without case, as Windows does.

### Rules that protect text
1. **Safe write:** write a temporary file in the same folder, flush it to disk, then replace the note in one step (`ReplaceFileW`, which keeps file attributes and permissions). Retry briefly if another program holds the file.
2. **No silent overwrite:** a save states which version it was based on (content hash). If the file differs, the save is refused as a conflict.
3. **Recovery:** the interface hands the engine the unsaved text about every 300 ms while typing. Target: at most 1 second of typing lost in a power cut.
4. **Do not change what was not edited:** an unedited note is never rewritten. A UTF-8 byte order mark, UTF-16 with a byte order mark and the line ending style are preserved. Other encodings open read-only with the reason. A note with mixed line endings is saved with its most common one, and only after an edit.
5. **Rename:** save open notes, record the plan in a log, rename, then update each linking note with rules 1 and 2. Failures are named. An interrupted rename is reported on the next start.
6. **Delete:** Recycle Bin only. If an item cannot be recycled, nothing is deleted.
7. **Outside changes:** the file watcher can miss events, so changed files are also found by size and time when the folder opens and the window regains focus.

### Link rules (our rules; Obsidian's exact behaviour was not verified)
`[[name]]`, `[[name|alias]]`, `[[name#heading]]` and `[[folder/name]]`. A path matches exactly. A bare name matches without case; if several notes match, the one in the linking note's folder wins, then the shortest path, then alphabetical order. Links inside code are ignored. The editor and the engine are tested against the same sample notes.

## Contract (sketch; fixed in the shared base)
Screen-by-screen needs: `docs/engine-needs.md`.

| Group | Operations and results |
|---|---|
| Folder | open folder; list notes and subfolders; rescan (called when the window regains focus) |
| Read | text with `\n` line ends, version, read-only flag with reason |
| Write | save with base version, returns the new version; a conflict carries the version on disk. Create with optional text (fails if the file exists, so it also covers saving again after an outside delete). Save a copy picks a free name and returns it. |
| Recovery | keep unsaved text; list (path, text, base version) and discard |
| Change | rename preview and rename (case-only rename allowed; result gives the new path, updated notes with versions, failures with reasons); delete preview and delete; read and dismiss an interrupted-rename report |
| Links | resolve targets, also for unsaved text (a missing one gives the path it would create); backlinks with line; outgoing links; graph to depth 1 or 2 with name, step and missing flag |
| Find | note names; full-text search with a limit, a "more" flag, line and match range |
| Index | state query: counting, ready, or failed with reason. Link queries and previews answer "not counted yet" differently from zero; search says when results are incomplete. |
| Events | note changed (with version), note deleted, list changed, indexing progress. Sent after the index is updated; the engine's own saves raise no "note changed". |

The engine restores each file's line ending style on save. Columns are counted in UTF-16 code units, as the editor counts. The interface applies the graph's drawing limits.

Errors are named values: not found, conflict, already exists, invalid name (with the reason: character, reserved name such as `CON`, trailing dot or space, empty, too long), read-only, disk full, Recycle Bin unavailable, outside the folder, other (with the system message).

Not part of the engine contract (Part B's shell): recent folders, tabs, cursor, window, theme, recent notes, folder picker, opening outside links, and holding the window open until the recovery copy is written. The picker and link opening probably need Tauri plugins, to be agreed with the other dependencies.

## Security
- Note text is untrusted. The MVP shows source only and never renders note content as HTML.
- Strict content security policy, no remote content, fonts shipped with the app.
- The interface gets the app's own commands only: no file system or shell permission. The engine rejects any path that resolves outside the opened folder, including through links and junctions.
- Ctrl+click opens only `http`, `https` and `mailto` outside links, in the default browser.
- Logs hold no note text.
- WebView2's built-in shortcuts (print, find, zoom, reload) must be switched off or handled, or they collide with the app's keys.

## Technical requirements and targets (proposed, unmeasured)
Sample: 5,000 notes, about 25 MB, on the development PC.

| Measure | Target |
|---|---|
| Cold start to typing | under 1.5 s |
| First index | under 10 s, window usable meanwhile |
| Search | under 100 ms |
| Open a 1 MB note | under 200 ms, typing without visible lag |
| Memory, all processes | under 250 MB |
| Installer | under 15 MB |
| Crash during save, repeated 1,000 times | every file is the old or the new text, never a mix |

Tests: engine unit and integration tests, the crash test, a generated large folder, contract tests shared with the fake engine, and interface tests by Part B.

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

## Operations
Local builds with the MSVC tools (installed). No hosting, telemetry or running cost. The installer is unsigned, so Windows SmartScreen will warn. Updates are manual. The user's backup is their own copy of the notes folder.

## Sources (read 2026-12-23)
- CodeMirror: <https://codemirror.net/>
- Tauri: <https://v2.tauri.app/start/prerequisites/>, <https://v2.tauri.app/security/capabilities/>, <https://github.com/tauri-apps/tauri/security/advisories>
- trash: <https://github.com/Byron/trash-rs>, <https://github.com/Byron/trash-rs/pull/168>
- Rust interface surveys: <https://blog.wybxc.cc/blog/rust-gui-survey-2026/>, <https://github.com/GoldStrikeArch/rust-gui-desktop-ecosystem-state>
- Hanging indent in CodeMirror: <https://discuss.codemirror.net/t/making-codemirror-6-respect-indent-for-wrapped-lines/2881>
