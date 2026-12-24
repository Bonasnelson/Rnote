# RNotes: decisions

## 1. Markdown files are the truth
- Date: 2026-12-23. Status: Accepted by the user
- Context: notes must stay usable without the app.
- Decision: a folder of Markdown files holds the notes; the SQLite index can always be rebuilt from it.
- Alternatives: a database as the store, rejected because it locks the notes in.
- Consequences: the app must handle changes made by other programs.
- Evidence: `docs/discovery/project-vision.md`

## 2. Tauri 2 with CodeMirror 6, Rust engine
- Date: 2026-12-23. Status: Accepted by the user
- Context: the editor and the approved design decide the product; the engine must be in Rust.
- Decision: Tauri 2, CodeMirror 6 and a Rust engine crate with no Tauri dependency.
- Alternatives: egui (weaker editor), native Win32 (editor and accessibility written by hand).
- Consequences: two languages; more startup time and memory than a native app. Reconsider if the experiment misses its limits. The engine carries over to another interface.
- Evidence: `docs/architecture/technical-architecture.md`, including the experiment of 2026-12-23. The owner accepted an interface in TypeScript on 2026-12-23.

## 3. A save never overwrites a version it has not seen
- Date: 2026-12-23. Status: Accepted by the user
- Context: other programs edit the same files.
- Decision: every save names its base version and is refused on a mismatch; writes replace the file in one step, keeping a backup until the replaced version is confirmed.
- Alternatives: last write wins, rejected because it loses text.
- Consequences: the interface must handle conflicts.
- Evidence: `docs/architecture/technical-architecture.md`, `docs/ux-flows.md`

## 4. Delete only to the Recycle Bin, with `trash` 5.4.2
- Date: 2026-12-23. Status: Accepted by the user
- Context: Windows can delete permanently where no Recycle Bin exists.
- Decision: use the pinned final release of `trash`, which fails instead of deleting permanently, behind one function.
- Alternatives: own Windows Shell code (more unsafe code to keep correct); move to an app trash folder (not what was asked).
- Consequences: the library gets no more fixes; replace it if a problem appears. Refusal on a network share must be tested in phase 2.
- Evidence: <https://github.com/Byron/trash-rs/pull/168>

## 5. Tabs under the normal title bar
- Date: 2026-12-23. Status: Accepted by the user
- Context: tabs in the title bar need a custom window frame with its own buttons, drag area and snap layouts.
- Decision: keep the Windows title bar; tabs sit in a strip below it.
- Alternatives: custom frame, rejected as effort and risk without a user need.
- Consequences: a little less height for the note.
- Evidence: `DESIGN.md`

## 6. Join after each phase
- Date: 2026-12-23. Status: Accepted by the user
- Context: a single join at the end would show contract mismatches last.
- Decision: engine and interface are joined at the end of phases 1, 2 and 3.
- Alternatives: one join at the end.
- Consequences: more joins, each small.
- Evidence: `docs/planning/implementation-roadmap.md`

## 7. Keep SQLite for the index
- Date: 2026-12-23. Status: Accepted by the user
- Context: for a small folder an in-memory link map and text scan might be enough.
- Decision: keep the SQLite index with FTS5.
- Alternatives: in-memory search, rejected because startup would read every note.
- Consequences: index rebuild and query escaping have to be handled.
- Evidence: `docs/architecture/technical-architecture.md`

## 8. Redesign after the owner's mockup
- Date: 2026-12-23. Status: Accepted by the user
- Context: the owner wants a light window with a sidebar, note cards and a right panel.
- Decision: copy the look and layout in steps, keeping files local, Markdown marks visible, links and graph in the right panel, and a formatting toolbar.
- Alternatives: accounts, members and shared workspaces (they need a server); a formatted view (needs another editor).
- Consequences: the earlier design direction and "No toolbar" in `DESIGN.md` are replaced as each step lands.
- Evidence: `docs/specs/2026-12-23-redesign.md`
