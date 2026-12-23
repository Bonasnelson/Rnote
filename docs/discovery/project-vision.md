# RNotes: project vision
Status: Gates 1 and 2 approved (2026-12-23). Next: research, stack and architecture, then Gate 3.

Name: RNotes (chosen 2026-12-23). Note: an unrelated Rust handwriting app is called Rnote (github.com/flxzt/rnote).

## Decided by the user, 2026-12-23
- A notebook platform with plain-text editing as its base, written in Rust, for Windows.
- A portfolio project: polish, tests, README and demo matter more than feature count.
- The first version is known for linked notes and a graph.
- A folder of Markdown files is the truth. The SQLite index can always be rebuilt from it.
- AI comes after the MVP, opt-in and off by default.
- Independent of the Knowledge Graph Everything project.
- Built in two parts, engine and interface, joined at the end.

## Approved at Gate 1, 2026-12-23
- Problem: notes in plain files are easy to own but hard to connect; tools that connect them are often heavy.
- Why look at this next to Obsidian: an open-source, small and measurably fast app whose engine is tested against text loss.
- Success: a visitor understands the app from a 60-second demo; no text lost in crash tests; search and startup measured on a large sample folder. Targets are set at Gate 3.

## Product direction, approved at Gate 2, 2026-12-23
Main journeys:
1. Open a notes folder, create or open a note in a tab, and write. It saves itself.
2. Type `[[`, pick a note, follow the link, and see backlinks and the local graph.
3. Find a note with full-text search, or find and replace inside a note.
4. After a crash of the app or the PC, reopen with no text lost.

| Stage | Features |
|---|---|
| MVP | Notes folder, tabs, Markdown editing, find and replace, autosave and crash recovery, warning on outside changes, `[[links]]` with completion, backlinks, full-text search, local graph, light and dark themes, link update on rename, quick switcher, create a note from a missing link |
| V1 | Tags, rendered preview, full graph, single files outside a folder, image paste, spellcheck, HTML export |
| V2 | Opt-in AI, version history, canvas, table views |
| Future | PDF annotation, web clipper, printing |
| Not planned | Collaboration, sync, plugin marketplace, mobile |

- The MVP editor shows Markdown source with highlighting, not a live preview.
- The first real user is the project owner. Links follow the Obsidian forms `[[name]]`, `[[name|alias]]` and `[[name#heading]]`.

## Open questions
- Independent reviews: 4 (Plan, UI, UX on paper, UI again).
- Stack (Gate 3). Whether the brief's AgentDB is needed: probably not, links fit in the SQLite index.
