# RNotes: user flows and screen states

Behaviour comes from `docs/requirements/PRD.md`, look from `DESIGN.md`. Approved by the owner on 2026-12-23, with the review fixes of the same day.

## Screens
| Screen | Holds | Opens from |
|---|---|---|
| Main | tabs under the Windows title bar, folders, note cards, formatting toolbar, note under its title and tags, margin, status line | starting the app |
| No folder (in the file list's place) | "No folder open", "Open folder", recent folders, notices about folders | no usable folder |
| Search (in the file list's place) | query, results | Ctrl+Shift+F |
| Quick switcher (floating) | query, note names | Ctrl+P |
| Save as (the Windows box) | name and folder of an untitled note | Ctrl+S on one, or "Save" when closing it |
| Rename (floating) | name field with the current name, errors under it | F2, tab or file context menu |
| Menu (floating) | every command with its shortcut | status line "Menu" button |
| Find bar (over the note column) | find, count, match case; Ctrl+H adds a replace row | Ctrl+F, Ctrl+H |
| Completion (at the caret) | note names with folder | typing `[[` |
| Settings (dialog) | theme (Windows, light, dark), notes folder | Ctrl+, |

Margin order: local graph, "Links here" (backlinks with the quoted line), "Links from this note".

**Opening a note:** every note opens in its own tab, and an open one is switched to. No back button is needed. Tabs shrink to 128px, then the strip scrolls and keeps the current tab in view. While tabs are out of view, a "More tabs" button at the end of the strip lists every open tab. Tabs with the same name add the folder, and a tooltip shows the full path. The tab menu has Rename, Delete, Close, Move left and Move right. A note that could not be saved, or waits for an answer, shows a warning icon on its tab, is named "not saved" to screen readers, and is counted in the status line ("2 notes not saved").

**Search:** Ctrl+Shift+F puts search in the file list's place, opening the list (over the page below 1000px) if it is closed. Results are grouped by note, with their matching lines, and stay while you open them. Arrows move, Enter opens. At most 50 notes, then "Showing the first 50". Esc inside search brings the file list back; Esc in the note leaves search open.

**File list:** the sidebar holds "All notes" and the folders that have notes, by name; Right and Left open and close a folder. Beside it is one card for each note of the chosen folder and those below it, newest first, with its name, date and first lines; arrows, Home and End move between cards and Enter opens. A folder left without notes gives way to "All notes". F2 and Delete act on notes only; folders are not renamed or deleted in the MVP.

**Tags:** the note's tags sit under its title with "Add tag". Its box lists the tags of other notes, or takes a new name and one of six colours; Enter adds, Esc closes, and one Ctrl+Z undoes. Pressing a tag's name chooses its colour; × takes it off the note. A new name has no spaces (letters, digits, `-`, `_`, `/`, not only digits) and matches without case. Tags are the `tags` list in the note's front matter; a form the app does not understand is left alone and the row says to edit it in the note. A read-only note shows its tags and offers no change. Once a note has a tag, the sidebar lists "Tags" with a colour dot and count each. Choosing one shows its notes from every folder; "All notes" or a folder shows them all again, and a tag no note has any more gives way to "All notes". Cards show two chips and "+N". Notes that are online-only are counted as not checked. Tags cannot be renamed or deleted across notes.

**Completion:** lists note names from the file list, so it works while indexing. Enter inserts `[[name]]`, with the folder path when the bare name would reach another note, and puts the caret after `]]`. Typing `|` or `#` closes the list. When no name matches, Enter on the line that says so closes the link.

## Journeys
1. **First run:** the main window opens with an empty "Untitled" note, ready to type in. Ctrl+S asks for the name and folder; that folder opens and lists the note.
2. **Write and link:** Ctrl+N. Write, type `[[`, choose with arrows, Enter. Ctrl+S names it. The margin updates.
3. **Link first, write later:** type `[[New idea]]`, Ctrl+Enter on it. The note is created beside the current one (or in the folder the link names, made if missing) and opens. If the name cannot be used, the app says why.
4. **Find:** Ctrl+P by name, or Ctrl+Shift+F by words. Enter opens at the match.
5. **Follow connections:** F6 to the margin, arrows, Enter. A backlink opens at its line.
6. **Rename:** F2 (file list or editor), type, Enter. If notes link to it, confirm the number. Affected notes are saved first; typing in them waits while the status line shows "Updating 12 of 40". Notes that could not be updated are named.
7. **Delete:** Delete in the file list, or Ctrl+Shift+Delete for the current note. Confirm. The note is saved first; if that fails, nothing is deleted. The tab closes.

## States
| Area | Loading | Empty | Error |
|---|---|---|---|
| File list | "Reading folder…" | Cards: "No notes yet." Create | none; the note area says it |
| Notes folder lost | | | In the note area, above an open note: "Can't reach <path>. RNotes has deleted no note, and keeps what you type. <reason>" Try again, Choose another. No note counts as deleted; typing is kept as recovery text. |
| No folder | | "No folder open" Open folder. Writing still works | A folder that cannot be read says why. A missing folder says why, with "Remove from list". Recovery text for it: "Unsaved text from <folder> is kept. It comes back when the folder opens." |
| Restored tab | | | "“X” is no longer here." Close |
| Note | shown only if opening takes over 200ms | "No note open. Ctrl+P opens one, Ctrl+N writes a new one." New note | "Can't open “X”. <reason>" |
| Links here | margin hidden | "No notes link here yet. Type [[ in another note to link to this one." | "Can't count links. <reason>" |
| Links from this note | margin hidden | "No links yet. Type [[ to connect this note." | same |
| Search | "Still indexing. Results may be incomplete." | "Type to search all notes." / "No notes contain “x”." | "Search failed. <reason>" Try again |
| Quick switcher | none | "No notes match “x”." | none |
| Completion | none | "No note named “x”. Close with ]] and follow it to create it." | none |
| Find bar | none | "No results" | none |

The open folder's name stands beside the "Notepads" heading. "Create" at the bottom of the sidebar makes a new note, with or without a folder. Until links are counted there is no margin, "Links" button or command ("Links and graph" once there is a graph).

While links are being counted, the app never shows "no links" or "0 notes". A link whose target is not known yet has a dotted underline, is not shown as missing, and cannot create a note.

A link to a heading that does not exist opens the note at the top and says "No heading “x”.". Hovering a link says "Ctrl+click to open". Counts use "1 note" and "2 notes". An untitled note has no file, so its margin says "Links show once the note is saved.". Under the lists, notes that could not be read are counted: "2 notes are online-only and were not checked.".

## Problems with a note
Shown as a bar above the text, not a dialog. It stays until answered, and typing keeps working. F6 reaches it, every bar is announced with the note's name, and after an answer focus returns to the note.

| Case | Message | Actions (first is primary) |
|---|---|---|
| Save failed | "Not saved. <reason>. Your text is still here." | Retry, Save a copy, Copy all text |
| Save a copy failed | "No copy saved. <reason>. Your text is kept for recovery." | Retry, Copy all text |
| Changed outside, no edits | "Reloaded. Another program changed this note." | Dismiss |
| Changed outside, unsaved edits | "Another program changed this note. You also have unsaved edits." | Keep both, View theirs, Use theirs, Keep mine |
| Moved or deleted outside | "This note was moved or deleted outside RNotes. Your text is still here." | Save again, Close |
| Read only | "Read only. <reason>." | Dismiss |
| After a crash | "Restored text that was not saved before the app closed." | Keep restored, Use saved file |
| Untitled note not saved | "Not saved. “X” already exists." or "Not saved. <reason>" | Dismiss |

- The conflict bar explains each action on its own line. "Keep mine" says it replaces the file; "Use theirs" says it replaces your text, and Ctrl+Z brings yours back.
- A failed save, and a lost folder, have a red icon; every other bar has a warning icon.
- "View theirs" opens the version on disk in a read-only tab. Its bar says so and offers "Back to my version".
- "Keep both" saves your text as "X (my copy)" and the tab moves to that copy, so what you see does not change.
- "Close" after a move or delete asks first.
- A reload from outside clears undo history, so Ctrl+Z cannot write old text over the other program's change.
- Autosave is off for a note while its bar about the file is unanswered, so nothing is overwritten.
- Every note with restored text opens a tab.

## Status line
Save state ("Saved", "Saving…", "Not saved", and "Not saved yet" for an untitled note) and index state ("Indexing…", "Index failed. <reason>" with Rebuild, "Updating 12 of 40") have separate places. A screen reader announces "Not saved" at once and does not repeat "Saved". It holds the "Menu" button, and buttons for any closed panel: "Notes" (file list) and "Links" (margin; "Links and graph" once there is a graph).

## Dialogs
Esc cancels. Focus starts on the primary action, except on delete and on anything that discards text, where it starts on Cancel.

| Title | Text | Buttons |
|---|---|---|
| Delete “X”? | "It goes to the Recycle Bin. 3 notes link to it; those links will show as missing." | Move to Recycle Bin, Cancel |
| Rename to “Y”? | "3 notes that link to it will be updated." | Rename and update links, Cancel |
| Can't delete “X” | "The Recycle Bin is not available for this folder. Nothing was deleted." | Close |
| Can't rename “X” | "Links could not be counted. <reason>" | Close |
| Renamed to “Y” | "2 notes updated. Not updated: “Z” (read-only)." Also shown after a rename finished at start, if anything failed. | Close |
| “X” is not saved | "<reason>" | Save a copy, Keep for later, Cancel |
| Close “X”? | "The file is gone and its text is saved nowhere else." | Save again, Discard text, Cancel |
| Save “Untitled”? | "It has no file yet. “Don't save” deletes its text." An empty note closes without asking. | Save, Don't save, Cancel |
| Close RNotes? | "Your untitled notes could not be written to disk. Closing loses what is not saved there." | Cancel, Close anyway |

"“X” is not saved" appears when closing a tab, switching folder or closing the app would leave text that cannot be written (failed save or unanswered conflict). "Keep for later" keeps a recovery copy, restored the next time the folder opens. If that copy cannot be written either, the app stays open and offers "Copy all text".

While links are still being counted, both confirmations say "Counting links…" and wait. If counting failed, delete says "Links could not be counted." and still works; rename is refused.
A name that cannot be used says why under the field: "A file name cannot contain “?”." or "“Y” already exists."

## Keyboard
| Keys | Action |
|---|---|
| Ctrl+N / Ctrl+P | New note / quick switcher |
| Ctrl+Shift+F | Search all notes |
| Ctrl+F / Ctrl+H | Find / replace in the note; Enter and Shift+Enter move |
| Ctrl+S | Save now; an untitled note asks where |
| Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+W | Next tab, previous tab, close tab |
| Ctrl+Enter | Open the link under the caret |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Ctrl+B / Ctrl+I / Ctrl+K | Bold / italic / link, in the note |
| Ctrl+plus, minus, 0 | Zoom note text, column and gutter; remembered |
| F6 / Shift+F6 | Move between tabs, folders, note cards, toolbar, problem bar, note, margin |
| Ctrl+Shift+E | File list: open and focus; press again to close |
| Ctrl+Shift+M | Margin: open and focus; press again to close |
| F2 | Rename the note selected in the file list, or the current note |
| Delete (file list) | Delete the note |
| Ctrl+Shift+Delete | Delete the current note |
| Shift+F10 | Context menu (file list, tabs) |
| Ctrl+Shift+O / Ctrl+, | Open folder / settings |
| Esc | Close the topmost floating thing and return to the note |

No Ctrl+Alt shortcuts: on many keyboards AltGr sends the same keys. Tab indents inside the note; F6 is the way out. The toolbar is one Tab stop: Left, Right, Home and End move between its buttons, Enter presses one and focus returns to the note.

## Local graph
- **Data:** the current note and its direct neighbours, in either direction. "Show 2 steps" adds their neighbours.
- **Layout:** current note in the centre, neighbours in two columns, filled down the left then the right in name order. Positions are computed once, with no physics and no motion.
- **Two steps (280px):** direct neighbours stay in the inner columns (x 72 and 208, centre 140). Second-step notes are 6px dots in outer columns (x 16 and 264), placed beside their first direct neighbour in name order. Rows are 32px; the graph is at most 400px high, and what does not fit counts as not drawn. "Show 2 steps" is a button under the graph that then reads "Show 1 step".
- **Marks:** current note a larger accent dot (12px), neighbours muted dots (8px), a missing note a dashed ring. Size, position and dashes carry the difference, so colour is not needed. Lines are 1px `edge`, without arrows; the two lists give direction.
- **Labels:** above the current note and each direct neighbour, cut at about 18 characters, full name on hover or focus. Outer nodes are labelled on hover or focus only.
- **Crowded:** at most 10 direct (the first in name order) and 30 nodes in total are drawn, then "12 more not drawn".
- **Empty or unknown:** as in the States table. A graph with one lonely dot is not drawn.
- **Keyboard and screen reader:** the graph is one Tab stop; arrows move between nodes, Enter opens. The lists hold the same notes.
- **Hit targets:** at least 24px around each dot.
