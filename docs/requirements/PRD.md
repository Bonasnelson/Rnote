# RNotes: user requirements (MVP)

The user side of the requirements. Technical requirements (encodings, safe writes, size and speed targets) are written separately with the architecture. Scope comes from `docs/discovery/project-vision.md`.

User: someone who writes linked notes daily and works from the keyboard.

## 1. Notes folder
I want to point the app at a folder of Markdown files so my notes stay mine.
- Opening a folder lists its `.md` files and the subfolders that hold one. Other files are not listed, nor are hidden or dot folders such as `.obsidian` and `.trash`.
- The app opens ready to type, without asking for a folder.
- Notes show as cards, newest first, each with its name, date and first lines; choosing a folder narrows them to it and those below. A note that is only online in a cloud folder is not downloaded to show its first lines.
- A new note is "Untitled" until it is saved. Saving asks for the name and folder; the note is then a file in that folder and its title is the file name. Saving never replaces an existing file.
- An empty folder says so and offers "Create".
- A folder that cannot be read says why and offers to open another. Writing still works.
- The last folder reopens. With no folder open, recent folders are listed in the file list's place.
- A folder that becomes unreachable says so, and its notes are not treated as deleted.
- One app window: a second start focuses it.

## 2. Tabs
I want several notes open so I can move between them.
- Open, close, switch and reorder tabs from the keyboard; reorder also by dragging or from the tab menu.
- A tab whose note is not saved is marked.
- Opening an already open note switches to its tab.
- Restarting brings back untitled notes with their text.
- Restarting restores tabs, the active tab, cursor positions and window position.

## 3. Markdown editing
I want to write Markdown source that is easy to scan.
- Headings, emphasis, lists, quotes, code, links and `[[links]]` are highlighted. Markup stays visible.
- Highlighting never changes the file.
- Undo and redo work per note. Long lines wrap.
- A toolbar above the note adds or removes the marks for headings, lists, bold, italic, strikethrough, links, a table and clear formatting. Bold, italic and link also have shortcuts. Each press is one undo step and never touches front matter or code blocks.
- Zoom in, out and reset with Ctrl+plus, Ctrl+minus and Ctrl+0.

## 4. Find and replace
I want to find and change text in the open note.
- Ctrl+F finds, Ctrl+H replaces. Matches are highlighted and counted ("3 of 12").
- Enter and Shift+Enter move between matches and wrap.
- Match case is an option. Replace one or all; "replace all" is one undo step.
- No match says "No results" and leaves the cursor where it was.

## 5. Autosave and crash recovery
I want never to think about saving and never to lose text.
- Changes are saved 1 second after typing stops, at the latest every 10 seconds while typing, and on tab switch and close. Ctrl+S saves now.
- An untitled note has no file. Its text is kept in the app's data folder 1 second after typing stops. Closing its tab asks "Save", "Don't save" or "Cancel"; closing the app keeps it and asks nothing.
- Closing a note, switching folder or quitting never drops text that could not be saved without asking.
- The app shows whether the note is saved. Saving is quiet; failure is not.
- A failed save says what failed, keeps the text, and offers retry and "save a copy".
- After a crash or power cut, reopening restores unsaved text and says it did; I can keep it or use the saved file.

## 6. Outside changes
I want to know when another program changes a note.
- A changed note with no unsaved edits reloads and says so.
- With unsaved edits, nothing is overwritten: I can look at the other version, then choose "keep mine", "use theirs" or "keep both".
- A note moved or deleted outside keeps its text in the tab and offers to save it again.

## 7. Links and completion
I want to link notes while writing.
- Typing `[[` lists notes. Any word of a title matches; the folder is shown. Arrows choose, Enter inserts, Esc closes.
- `[[name]]`, `[[name|alias]]` and `[[name#heading]]` work, as Obsidian writes them.
- Ctrl+click or Ctrl+Enter on a link opens it.
- Block links and embeds do not create notes; image and other file embeds are never "missing notes".
- With two notes of one name, the inserted link names the folder.
- A link to a missing note looks different by more than colour.

## 8. Create from a missing link
I want to link first and write later.
- Following a missing link creates the note, in the current note's folder, and opens it.
- A name that cannot be a file name says why. `# [ ] ^ |` are refused too, since they break links.

## 9. Backlinks
I want to see what points here.
- A panel lists notes that link to the current note, each with the line around the link.
- Choosing one opens it at that line.
- None says "No notes link here yet. Type [[ in another note to link to this one."

## 10. Link update on rename
I want renaming to keep links working.
- Renaming a note updates the links to it, keeping aliases and headings.
- Before changing other files, the app says how many notes will change.
- A note that cannot be updated is named; nothing fails silently.
- A rename stopped by a crash is finished at the next start.
- A name that already exists is refused and nothing changes.

## 11. Full-text search
I want to find any note by its words.
- Ctrl+Shift+F searches all notes. Results show title, folder and the matching line.
- Every word must appear, also inside a longer word; "quoted text" is a phrase; case and accents are ignored.
- Enter opens the note at the match.
- While the index is still being built, search says results may be incomplete.

## 12. Quick switcher
I want to jump to a note by name.
- Ctrl+P opens a list, recent notes first; typing filters by any word.
- Enter opens. Every note opens in its own tab, and an open one is switched to.

## 13. Local graph
I want to see how the current note connects.
- Shows the current note and its direct neighbours; depth 2 on request.
- Every node shown is labelled or can be read on focus; choosing one opens it.
- Missing notes look different by more than colour.
- The same connections are available as a list for keyboard and screen reader use.
- No links says so and shows how to make one. Too many to draw says how many are hidden.

## 14. Light and dark themes
- Follows the Windows setting and changes without a restart; can be fixed to light or dark in settings.
- Text contrast is at least 4.5:1 in both.

## 15. Delete a note
I want to remove a note without losing it for good. Added to the MVP by the owner, 2026-12-23.
- Delete from the file list or the current tab, by keyboard or mouse. It goes to the Windows Recycle Bin.
- The app asks first, naming the note and how many notes link to it.
- The tab closes. Links to the note stay as written and show as missing links.
- Unsaved text is saved before the note is moved, so the recycled file is complete. If that fails, nothing is deleted.
- If the Recycle Bin is not available (for example on a network drive), nothing is deleted and the app says why.

## Decisions by the owner
All behaviours above were approved on 2026-12-23, including the review fixes. One menu button lists every command with its shortcut. Moving notes between folders, and renaming or deleting folders, is not in the MVP. On 2026-12-23 the owner decided the app starts like Windows Notepad: no folder is needed to write, and it is asked only when a new note is saved.
