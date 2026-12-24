# RNotes: project vision
Status: scope, stack, specification and design approved (2026-12-23). Next: task plans in `docs/plans/`.

Name: RNotes (chosen 2026-12-23). Note: an unrelated Rust handwriting app is called Rnote (github.com/flxzt/rnote).

## Decided by the user, 2026-12-23
- A notebook platform with plain-text editing as its base, written in Rust, for Windows.
- A portfolio project: polish, tests, README and demo matter more than feature count.
- The first version is known for linked notes and a graph.
- A folder of Markdown files is the truth. The SQLite index can always be rebuilt from it.
- AI comes after the MVP, opt-in and off by default.
- Independent of the Knowledge Graph Everything project.
- Built in two parts, engine and interface, joined after each phase (changed from "at the end" on 2026-12-23, after the plan review).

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
| MVP | Notes folder, tabs, Markdown editing, find and replace, autosave and crash recovery, warning on outside changes, `[[links]]` with completion, backlinks, full-text search, local graph, light and dark themes, link update on rename, quick switcher, create a note from a missing link, delete a note to the Recycle Bin, tags (brought forward from V1, 2026-12-24) |
| V1 | Rendered preview, full graph, single files outside a folder, image paste, spellcheck, HTML export |
| V2 | Opt-in AI, version history, canvas, table views |
| Future | PDF annotation, web clipper, printing |
| Not planned | Collaboration, sync, plugin marketplace, mobile |

- The MVP editor shows Markdown source with highlighting, not a live preview.
- The first real user is the project owner. Links follow the Obsidian forms `[[name]]`, `[[name|alias]]` and `[[name#heading]]`.

## Worth building?
Obsidian and similar tools already serve the daily need, so for personal use alone there would be no reason to build this. The value is a finished, measured, open-source app as a portfolio piece. Running cost is zero; the cost is build and upkeep time.

## Assumptions not yet checked
| Assumption | If wrong | How to check | Result |
|---|---|---|---|
| Hanging marks work in CodeMirror with a correct caret | Design or stack changes | Experiment | works (2026-12-23) |
| A webview app meets the startup and memory targets | "Small and fast" cannot be claimed | Experiment | warm start and memory met for a bare editor; cold start not measured |
| TypeScript for the interface is acceptable in a Rust portfolio project | Stack changes to egui | Ask the owner | accepted (2026-12-23) |
| Our link rules match an existing Obsidian folder well enough | Links show as missing | Open a copy of a real folder, phase 2 | open |
| A reader understands the app from a 60-second demo | The main goal is missed | Show one person, phase 4 | open |

## Risks
| Risk | Likelihood | Impact | Prevent | If it happens |
|---|---|---|---|---|
| Text is lost or overwritten | medium | high | Safe writes, version checks, recovery, crash tests | Stop features, fix first |
| The project is never finished | medium | high | MVP only; each phase leaves something usable | Cut the graph depth and rename updates last |
| Seen as an Obsidian copy | high | medium | Show safety tests and measured speed | Say it plainly in the README |
| The two parts do not fit at the join | medium | medium | Contract first, shared contract scenarios | Join phase by phase |
| Sync tools or antivirus block or change files | medium | medium | Retries, conflict handling | Report the file and keep the text |

## Open questions
- Stack approval (Gate 3): `docs/architecture/technical-architecture.md`.
- The AgentDB idea in the feature brief is not needed: links and search fit in the SQLite index.
