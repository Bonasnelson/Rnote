# RNotes

A local-first Markdown notebook for Windows, built with Rust, Tauri and Svelte.

RNotes keeps every note as a plain `.md` file in a folder you choose. On top of those files it adds
links, search, tasks, database views and capture tools, and the notes stay readable in any other
editor.

> RNotes is a portfolio project in active development. It is not affiliated with the
> [Rnote](https://github.com/flxzt/rnote) handwriting application.

![The main window: note list, editor, local graph and backlinks](images/notes-dark.png)

## Contents

- [Features](#features)
- [Privacy and data safety](#privacy-and-data-safety)
- [Current limitations](#current-limitations)
- [Getting started](#getting-started)
- [Project structure](#project-structure)
- [Keyboard shortcuts](#keyboard-shortcuts)

## Features

### Writing and reading

The editor hides Markdown marks until you edit their line, shows tasks as checkboxes and provides a
formatting toolbar, a slash menu and tabs. The preview (Ctrl+E) renders maths, Mermaid and PlantUML
diagrams, footnotes, citations, tables with formulas, highlighted code and sections embedded from
other notes. PlantUML needs a jar file that you choose in Settings.

![Preview of a note with equations, a diagram and a table](images/preview.png)

Also included: table of contents, folding, moving blocks by their handle, split editor, comparison
of two notes, note templates, spellcheck, find and replace, printing and HTML export. Single files
can be opened from outside the notes folder.

### Links and graph

- `[[name]]`, `[[name|alias]]` and `[[name#heading]]` links, with completion.
- A panel of links to and from the open note. Ctrl+click follows a link and creates the note if it
  does not exist.
- Renaming a note shows how many links will change, then updates them.
- A graph of the notes one or two links away, and a graph of the whole folder.

![Graph of every note in a folder and the links between them](images/graph.png)

### Tasks and planning

Tasks are ordinary checklist lines inside notes. A single inbox lists them across the folder, with
due and planned dates, priorities, repeats and dependencies.

![Upcoming tasks collected from several notes](images/tasks.png)

- **Reminders** appear as Windows notifications, also while RNotes is closed. They are off by
  default and require the installed application with Windows notifications enabled.
- **Calendar:** link a private calendar address to see its events (read only) and start a meeting
  note from one. The address is stored in Windows Credential Manager.
- Daily notes, weekly review, projects, reading list, habit and time tracking, saved searches and
  focus mode.

### Databases

Give notes a type with its own properties, links between records, rollups and formulas. Saved views
show the matching notes as a table, board, calendar, timeline or gallery, and can be combined into
dashboards. Rules can run when records are written. A separate canvas holds cards, notes and lines.

![A board view of experiment records grouped by status](images/board.png)

### Capture and documents

- Clip a web page in reader view with its source, or as the whole page.
- Start a note from the clipboard, capture a screen area, and attach files and pictures.
- View PDF, video and audio in the preview.
- Highlight, draw and add text on a PDF, and save the result as a new copy. The original file is not
  changed.
- Record audio, take a photo, scan a page, draw, convert handwriting to text and import `.eml`
  email.

![Highlights, a drawing and a typed comment on a PDF](images/pdf-markup.png)

### Search and organisation

Search covers all notes at once: every word must appear, quotes match a phrase, and case and accents
are ignored. Words recognised in pictures and scans are searchable too. A quick switcher opens a
note by name.

![Search results across all notes](images/search.png)

Notes can carry tags in six colours. Tags are saved as `tags:` in the note's front matter, so they
stay with the file.

![Adding a tag and choosing its colour](images/add-tag.png)

### Appearance

RNotes uses a dark theme by default and can follow the Windows setting. Animations stop when Windows
animation effects are turned off.

![The main window in the light theme](images/notes-light.png)

### Optional AI assistance

AI features are disabled until you choose a provider. You can use your own API key, or a local model
through Ollama, to summarise or rewrite a selection, suggest links and tags, and ask questions about
your notes.

## Privacy and data safety

- No account is required.
- RNotes connects to the internet only when you clip a web page, link a calendar or enable an online
  AI service. With Ollama, AI requests stay on your computer.
- Web pages and email are treated as untrusted: their scripts never run, and the preview does not
  load remote pictures.
- Notes are saved automatically, unsaved text is recovered after a crash, and earlier versions can
  be restored.
- A file changed by another program is not overwritten without asking.
- Deleted notes go to the Recycle Bin.

## Current limitations

- Notes cannot be moved between folders, and folders cannot be renamed or deleted, from within the
  application.
- No installer is published yet.
- Collaboration, sync, plugins and mobile versions are not planned.

## Getting started

### Prerequisites

- Windows
- [Rust](https://rustup.rs)
- [Node.js](https://nodejs.org)
- [Tauri prerequisites](https://tauri.app/start/prerequisites/)

### Run

```sh
npm install
npm run tauri dev
```

### Test

```sh
npm test
npm run check
npm run build
cargo test
```

## Project structure

| Folder | Contents |
|---|---|
| `crates/engine/` | Files, index, links and search, independent of Tauri |
| `src-tauri/` | Desktop shell, commands and sessions |
| `ui/` | Svelte interface |
| `contract/` | Generated TypeScript types and JSON scenarios shared by both sides |

## Keyboard shortcuts

| Keys | Action |
|---|---|
| Ctrl+N | New note |
| Ctrl+S | Save now |
| Ctrl+P | Go to note |
| Ctrl+Shift+F | Search all notes |
| Ctrl+F, Ctrl+H | Find, replace |
| F2 | Rename note |
| Ctrl+Shift+Delete (Delete in the note list) | Delete note |
| Ctrl+O, Ctrl+Shift+O | Open a file, open a folder |
| Ctrl+E | Preview |
| Ctrl+Shift+D | Today's note |
| Ctrl+. | Focus mode |
| Ctrl+B, Ctrl+I, Ctrl+K | Bold, italic, link |
| Ctrl+Tab, Ctrl+W | Next tab, close tab |
| Ctrl+Shift+E | File list |
| Ctrl+Shift+M | Links and graph |
| F6 | Next area |
| Ctrl+plus, Ctrl+minus, Ctrl+0 | Zoom |
| Ctrl+, | Settings |
