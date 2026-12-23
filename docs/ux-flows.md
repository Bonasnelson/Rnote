# RNotes: user flows and screen states

Behaviour comes from `docs/requirements/PRD.md`, look from `DESIGN.md`. Approved by the owner on 2026-12-23.

## Screens
| Screen | Holds | Opens from |
|---|---|---|
| Start | "Choose folder", recent folders | first run, or no usable folder |
| Main | tabs, file list, note, margin, status line | a folder |
| Search (in the file list's place) | query, results | Ctrl+Shift+F |
| Quick switcher (floating) | query, note names | Ctrl+P |
| New note (floating) | name field | Ctrl+N |
| Find bar (over the note column) | find, count, match case; Ctrl+H adds a replace row | Ctrl+F, Ctrl+H |
| Completion (at the caret) | note names with folder | typing `[[` |
| Settings (dialog) | theme (Windows, light, dark), notes folder | Ctrl+, |

Margin order: local graph, "Links here" (backlinks with the quoted line), "Links from this note".

**Opening a note:** every note opens in its own tab, and an open one is switched to. No back button is needed. Tabs shrink to 128px, then the strip scrolls and keeps the current tab in view **(proposed)**.

**Search:** results take the file list's place and stay while you open them. Esc brings the file list back.

## Journeys
1. **First run:** Start, choose folder, main window. An empty folder offers "New note".
2. **Write and link:** Ctrl+N, name, Enter. Write, type `[[`, choose with arrows, Enter. The margin updates.
3. **Link first, write later:** type `[[New idea]]`, Ctrl+Enter on it. The note is created beside the current one and opens.
4. **Find:** Ctrl+P by name, or Ctrl+Shift+F by words. Enter opens at the match.
5. **Follow connections:** F6 to the margin, arrows, Enter. A backlink opens at its line.
6. **Rename:** F2, type, Enter. If notes link to it, confirm the number. Open notes are saved first. Notes that could not be updated are named.
7. **Delete:** Delete in the file list, or Ctrl+Shift+Delete for the current note. Confirm. The tab closes.

## States
| Area | Loading | Empty | Error |
|---|---|---|---|
| File list | "Reading folder…" | "This folder has no notes." New note | "Can't read this folder. <reason>" Choose another |
| Note | shown only if opening takes over 200ms | "No note open. Ctrl+P opens one, Ctrl+N writes a new one." | "Can't open “X”. <reason>" |
| Links here | "Links not counted yet." | "No notes link here yet. Type [[ in another note to link to this one." | "Can't count links. <reason>" |
| Links from this note | "Links not counted yet." | "No links yet. Type [[ to connect this note." | same |
| Search | "Still indexing. Results may be incomplete." | "Type to search all notes." / "No notes contain “x”." | "Search failed. <reason>" Try again |
| Quick switcher | none | "No notes match “x”." | none |
| Completion | none | "No note named “x”. Close with ]] and follow it to create it." | none |
| Find bar | none | "No results" | none |

While links are being counted, the app never shows "no links" or "0 notes".

## Problems with a note
Shown as a bar above the text, not a dialog. It stays until answered, and typing keeps working.

| Case | Message | Actions (first is primary) |
|---|---|---|
| Save failed | "Not saved. <reason>. Your text is still here." | Retry, Save a copy |
| Changed outside, no edits | "Reloaded. Another program changed this note." | Dismiss |
| Changed outside, unsaved edits | "Another program changed this note. You also have unsaved edits." | Keep both, Keep mine, Use theirs |
| Deleted outside | "This note was deleted outside RNotes. Your text is still here." | Save again, Close |
| After a crash | "Restored text that was not saved before the app closed." | Dismiss |

- "Keep mine" says it replaces the file; "Use theirs" says it discards your edits. "Keep both" saves your text as "X (my copy)".
- Closing the window while a note is unsaved keeps a recovery copy, and says so before closing.
- Autosave is off for a note while its outside change is unanswered, so nothing is overwritten.

## Status line
"Saved", "Saving…", "Not saved", "Indexing…". A screen reader announces "Not saved" at once and does not repeat "Saved". Below 1200px it also holds the "Links and graph" button, which opens the margin **(proposed name)**.

## Dialogs
Focus starts on Cancel. Esc cancels.

| Title | Text | Buttons |
|---|---|---|
| Delete “X”? | "It goes to the Recycle Bin. 3 notes link to it; those links will show as missing." | Move to Recycle Bin, Cancel |
| Rename to “Y”? | "3 notes that link to it will be updated." | Rename and update links, Cancel |
| Can't delete “X” | "The Recycle Bin is not available for this folder. Nothing was deleted." | Close |
| Renamed to “Y” | "2 notes updated. Not updated: “Z” (read-only)." | Close |

While links are still being counted, both confirmations say "Counting links…" and wait.
A name that cannot be used says why under the field: "A file name cannot contain ?" or "“Y” already exists."

## Keyboard
| Keys | Action |
|---|---|
| Ctrl+N / Ctrl+P | New note / quick switcher |
| Ctrl+Shift+F | Search all notes |
| Ctrl+F / Ctrl+H | Find / replace in the note; Enter and Shift+Enter move |
| Ctrl+S | Save now |
| Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+W | Next tab, previous tab, close tab |
| Ctrl+Enter | Open the link under the caret |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+plus, minus, 0 | Zoom in, out, reset |
| F6 / Shift+F6 | Move between tabs, file list, note, margin |
| Ctrl+Shift+E | File list: open and focus; press again to close |
| Ctrl+Shift+M | Margin: open and focus; press again to close |
| F2 / Delete (file list) | Rename / delete |
| Ctrl+Shift+Delete | Delete the current note |
| Shift+F10 | Context menu (file list, tabs) |
| Ctrl+Shift+O / Ctrl+, | Choose folder / settings |
| Esc | Close the topmost floating thing and return to the note |

No Ctrl+Alt shortcuts: on many keyboards AltGr sends the same keys. Tab indents inside the note; F6 is the way out.

## Local graph
- **Data:** the current note and its direct neighbours, in either direction. "Show 2 steps" adds their neighbours.
- **Layout:** current note in the centre, neighbours in two columns, filled down the left then the right in name order **(proposed, replaces a ring: labels collided in the mockup)**. Positions are computed once, with no physics and no motion.
- **Marks:** current note a larger accent dot (12px), neighbours muted dots (8px), a missing note a dashed ring. Size, position and dashes carry the difference, so colour is not needed. Lines are 1px `edge`, without arrows; the two lists give direction.
- **Labels:** above each neighbour, cut at about 18 characters, full name on hover or focus. The centre dot is named on hover or focus only, since the page title names it **(proposed)**. With 2 steps, outer nodes are labelled on hover or focus only.
- **Crowded:** at most 10 direct and 30 nodes in total are drawn, then "12 more in the lists below".
- **Empty or unknown:** as in the States table. A graph with one lonely dot is not drawn.
- **Keyboard and screen reader:** the graph is one Tab stop; arrows move between nodes, Enter opens. The lists hold the same notes.
- **Hit targets:** at least 24px around each dot.
