# RNotes: implementation roadmap

Approved 2026-12-23. Two parts work at the same time: A on the engine, B on the interface against a fake engine. Each phase gets its own task plan and ends by joining both on the real app.

| Phase | Engine (A) | Interface (B) | Depends on | Main risk | Tests | You can try |
|---|---|---|---|---|---|---|
| 0. Base | Skeleton that builds with all dependencies, typed contract and scenarios, sample notes, installer build, cold start and recovery write measured | Theme tokens, fake engine, one real editor screen | Stack approved | Editor design does not work in the webview | Build, contract tests | The editor screen with sample notes |
| 1. Safe text | Open folder, read, safe save, recovery, conflicts, watcher, create, note names | File list, tabs, editor, problem bars, settings, session | Phase 0 | Text loss | Crash during save, conflict, encodings | Write notes; kill the app; nothing lost |
| 2. Links | Parsing, index, resolve, backlinks, rename, delete | Completion, links, margin lists, rename and delete dialogs | Phase 1 | A rename damages other notes | Link rules, interrupted rename, Recycle Bin refused | Link, rename and delete notes |
| 3. Find | Full-text search, graph data | Search, quick switcher, find and replace, local graph | Phase 2 | Slow on large folders | 5,000-note folder timings | Find anything; see the graph |
| 4. Finish | Fix engine side; measure targets | Fix interface side, README, demo | Phases 1 to 3 | Contract mismatch | Full walkthrough on the real app | The finished MVP |

At the end of phases 1 to 3 the fake engine is replaced on a join branch and the phase is tried on the real app. Success is measured at phase 4: the targets in `docs/architecture/technical-architecture.md`, the crash test, and a 60-second demo. V1, V2 and Future are listed in `docs/discovery/project-vision.md` and are not planned yet.
