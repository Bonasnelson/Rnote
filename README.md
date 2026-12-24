# RNotes

A local-first Markdown notebook for Windows, written in Rust with Tauri and Svelte.
Your notes are plain `.md` files in a folder you own. Link them with `[[names]]`,
group them with coloured tags, and keep using them in any other editor.

This is a portfolio project in active development. It is not related to the
[Rnote](https://github.com/flxzt/rnote) handwriting app.

![The notes list, the editor and the backlinks panel in the light theme](docs/images/notes-light.png)

## What works

- **Plain files.** Open a folder, or start writing at once and choose a folder when you save.
- **Editing.** Markdown with highlighting, a formatting toolbar and tabs.
- **Safety.** Notes save themselves, unsaved text comes back after a crash, and changes made by
  other programs are not overwritten without asking.
- **Links.** `[[name]]`, `[[name|alias]]` and `[[name#heading]]`, with completion and a panel of
  links to and from the note. Ctrl+click follows a link and creates the note if it is missing.
- **Tags.** Six colours, a tag list with counts, and chips on the note cards. Tags are saved as
  `tags:` in the note's front matter, so they stay with the file.
- **Light and dark**, following Windows or your own choice.

![Adding a tag and choosing its colour](docs/images/add-tag.png)

![The same window in the dark theme](docs/images/notes-dark.png)

## Not built yet

Search, find and replace, renaming notes with link updates, deleting notes, a quick switcher
and the link graph.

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
| Ctrl+Shift+O | Open a folder |
| Ctrl+B, Ctrl+I, Ctrl+K | Bold, italic, link |
| Ctrl+Tab, Ctrl+W | Next tab, close tab |
| Ctrl+Shift+E | File list |
| Ctrl+Shift+M | Links panel |
| F6 | Next area |
| Ctrl+plus, Ctrl+minus, Ctrl+0 | Zoom |
| Ctrl+, | Settings |

## Documents

- [Product vision](docs/discovery/project-vision.md)
- [Technical architecture](docs/architecture/technical-architecture.md)
- [Design system](DESIGN.md)
