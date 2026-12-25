# RNotes

A local-first Markdown notebook for Windows, written in Rust with Tauri and Svelte.
Your notes are plain `.md` files in a folder you own. Link them with `[[names]]`,
group them with coloured tags, and keep using them in any other editor.

This is a portfolio project in active development. It is not related to the
[Rnote](https://github.com/flxzt/rnote) handwriting app.

![The notes list, the editor, the graph and the backlinks panel](images/notes-dark.png)

## What works

- **Plain files.** Open a folder, or start writing at once and choose a folder when you save.
- **Editing.** Markdown marks stay hidden until you edit their line, tasks are checkboxes, with a
  formatting toolbar and tabs.
- **Safety.** Notes save themselves, unsaved text comes back after a crash, and changes made by
  other programs are not overwritten without asking.
- **Links.** `[[name]]`, `[[name|alias]]` and `[[name#heading]]`, with completion and a panel of
  links to and from the note. Ctrl+click follows a link and creates the note if it is missing.
- **A graph beside the note**, showing the notes one or two links away.
- **Search.** All notes at once: every word must appear, quotes make a phrase, and case and accents
  are ignored.
- **Find and replace** inside a note, and a quick switcher to jump to a note by name.
- **Rename and delete.** Renaming a note updates the links to it, after showing how many change.
  Deleted notes go to the Recycle Bin.
- **Tags.** Six colours, a tag list with counts, and chips on the note cards. Tags are saved as
  `tags:` in the note's front matter, so they stay with the file.
- **Dark and light**, dark by default, or following Windows.
- **Motion** that follows what you do, and stops when Windows animation effects are off.

### Writing and reading

- A rendered preview (Ctrl+E) with footnotes, citations, maths, tables with formulas, highlighted
  code, sections of other notes, and diagrams (Mermaid, or PlantUML with a jar file you choose).
- A slash menu, a table of contents, folding, moving blocks by their handle, a split editor, comparing
  two notes, note templates and spellcheck.
- A graph of the whole folder, version history with restore, printing and HTML export.
- Single files can be opened from anywhere, outside the notes folder too.

### Tasks and planning

- **Tasks** are checklist lines inside your notes, with due and planned dates, priorities, repeats and
  dependencies, all listed in one task inbox.
- **Reminders** as Windows notifications, also when RNotes is closed. They are off until you turn them
  on, and need the installed app and Windows notifications.
- **Calendar.** Link a private calendar address to see its events, read only, and start a meeting note
  from one. The address is kept in Windows Credential Manager.
- Daily notes, a weekly review, projects, a reading list, habit and time tracking, saved searches and
  focus mode.

### Databases

- Note types with their own properties, links between records, rollups and formulas.
- Saved views with filters, as a table, board, calendar, timeline or gallery, and dashboards.
- Rules that run when records are written.
- A canvas for cards, notes and lines.

### Bringing things in

- Clip a web page, start a note from the clipboard, capture a screen area, attach files and pictures.
- PDF, video and audio in the preview. Mark up a PDF and save it as a new copy.
- Record audio, take a photo, scan a page, find the words in pictures, draw, read handwriting and
  import `.eml` email.

### Optional AI

It is off until you choose one, and nothing is sent anywhere before that. Use your own API key, or a
model on your PC through Ollama, to summarise or rewrite a selection, get suggestions for links and
tags, and ask questions of your notes.

![Search results across all notes](images/search.png)

![Adding a tag and choosing its colour](images/add-tag.png)

![The same window in the light theme](images/notes-light.png)

## Not included

Moving notes between folders, and renaming or deleting folders, are not possible in the app yet.
There is no installer to download yet. Collaboration, sync, plugins and mobile are not planned.

## Run it

You need Windows with [Rust](https://rustup.rs), [Node.js](https://nodejs.org) and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev
```

## Test it

```sh
npm test
npm run build
cargo test
```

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
