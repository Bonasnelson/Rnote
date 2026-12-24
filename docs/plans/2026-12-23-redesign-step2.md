# Plan: redesign step 2 (colours, fonts, left sidebar)
Spec: docs/specs/2026-12-23-redesign.md

Builds on the untitled-notes plan (`2026-12-23-untitled-notes.md`): a new note needs no folder.

## Choices to approve with this plan
| Token | Light | Dark |
|---|---|---|
| surface | `oklch(1 0 0)` | `oklch(0.22 0.004 250)` |
| panel | `oklch(0.97 0.002 250)` | `oklch(0.19 0.004 250)` |
| text | `oklch(0.27 0.008 250)` | `oklch(0.91 0.003 250)` |
| muted | `oklch(0.50 0.008 250)` | `oklch(0.71 0.006 250)` |
| border | `oklch(0.92 0.003 250)` | `oklch(0.32 0.005 250)` |
| edge | `oklch(0.62 0.008 250)` | `oklch(0.57 0.008 250)` |
| accent (`#0b72bd`) | `oklch(0.5398 0.1434 248.5)` | `oklch(0.76 0.11 245)` |
| wash | `oklch(0.965 0.018 240)` | `oklch(0.30 0.045 245)` |
| on-accent | `oklch(1 0 0)` | `oklch(0.19 0.004 250)` |

`error` and `warning` stay. Lowest text contrast with these values: 4.58:1 (accent on wash, light).

- Notes use Segoe UI at the same sizes. The gutter grows from 64px to 72px, because `###### ` is 68.7px wide in Segoe UI. Source Serif 4 is removed from the app.
- Sidebar, top to bottom: "RNotes" with an icon, the "Notepads" heading with the open folder's name beside it, the tree of folders and notes, a full-width blue "Create" button that does what Ctrl+N does. With no folder open, the no-folder panel takes the tree's place; the name and "Create" stay.
- "All notes" and the note title above the page come with the cards in step 3. Tags, search and Trash appear only when they work.

## Tasks
- [x] 1. New colours
  Files: `ui/src/theme/tokens.css`, `DESIGN.md` (front matter, Colors and its measured contrast)
  Test: the existing `token_contrast` tests pass with the new values
  Verify: `npx vitest run ui/src/theme/token_contrast.test.ts` -> all pass; both themes checked on screen
  Done: `npx vitest run ui/src/theme/token_contrast.test.ts` -> 4 passed; screen check recorded under task 3

- [x] 2. Segoe UI for notes
  Files: `ui/src/theme/tokens.css` (`--font-note: "Segoe UI", system-ui, sans-serif`), `ui/src/theme/theme.css` (drop the four font imports), `ui/src/editor/decorate.ts`, `ui/src/editor/theme.ts`, `ui/src/editor/editor.test.ts`, `package.json` (`npm uninstall @fontsource/source-serif-4`), `DESIGN.md` (Typography, Layout)
  Test: with these widths in `decorate.ts` (in em: `#` 0.59, `>` 0.68, `-` 0.40, `*` 0.42, `+` 0.68, `.` 0.22, `)` 0.30, space 0.27, tab 1.10, others 0.54), `hangs ###### six` fails at a 64px limit and passes at 72px
  Verify: `npx vitest run ui/src/editor/editor.test.ts` -> all pass; `npm run build` -> built; search for `Source Serif` and `source-serif` in `ui/`, `package.json` and `DESIGN.md` -> no match
  Done: `hangs ###### six` failed at 64px, then `npx vitest run ui/src/editor ui/src/theme` -> 43 passed; build ok; no `Source Serif` left. The problem bar and page padding also moved to 72px

- [x] 3. Left sidebar
  Files: `ui/src/files/Sidebar.svelte` (new: name, the panel, "Create"), `ui/src/files/FileList.svelte`, `ui/src/files/NoFolder.svelte`, `ui/src/layout/Layout.svelte` (sidebar on `surface`), `ui/src/theme/icons.ts`, `ui/src/Main.svelte` (the page's "New note" and "Try again" buttons become plain, so "Create" is the only blue button), `DESIGN.md` (Layout, Components: current row is `wash` with accent text, no side stripe), `docs/ux-flows.md`
  Test: none: markup and styling. The icon test covers the new icons
  Verify: `npm run check` -> 0 errors; in the browser, both themes, 1440x900, 720x480 and 360x640: "Create" and Ctrl+N open the same thing, Tab and F6 reach the tree and "Create", no sideways scroll, no console errors
  Done: `npm run check` -> 210 files, 0 errors; browser 1440x900, 720x480, 360x640, both themes: Tab from the tree reaches "Create", F6 cycles the zones, marks hang in line, no sideways scroll, no console errors. A problem bar's first answer is still blue beside "Create"

- [x] 4. Whole check
  Files: `docs/requirements/PRD.md` only if it describes the look or the sidebar
  Test: the whole suite
  Verify: `npm test`, `npm run check`, `npm run build` -> pass; `npm run tauri dev` -> marks hang in line in the real window, and an open tab with unsaved text and the theme setting behave as before
  So far: `npm test` -> 126 passed; `npm run check` -> 0 errors; `npm run build` -> built; in the desktop window headings, numbered and bulleted marks hang and their words align with the prose (x=292); Dark on a light system, an empty folder and a long folder name at 720x480 checked in the browser. Desktop window with a test data folder, 2026-12-24: an unsaved tab and the Dark setting survive closing and reopening.

## Review focus
- `###### `, `99. `, `> > - ` and tab-indented items in Segoe UI -> the marks still hang and the words stay aligned; tested in task 2
- Empty folder -> one "Create" button, not a second "New note" in the sidebar, and it has focus when nothing else does; tested in task 3
- No folder open, or the folder lost or unreadable -> "Create" stays and makes an untitled note; tested in task 3
- Many notes or a very long folder name, at 720x480 -> the tree scrolls, the name is cut off with a tooltip, "Create" stays visible at the bottom; tested in task 3
- Theme set to Dark while Windows is light -> the new dark colours apply everywhere; tested in task 1
