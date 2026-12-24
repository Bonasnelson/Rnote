# Untitled notes, folder asked at save
Goal: the writer opens RNotes and types at once, as in Windows Notepad; a folder is asked for only when saving.
Non-goals: two folders open at once; saving as anything but Markdown; any change to how saved notes autosave.
Approach: unsaved notes live in the interface and in `%APPDATA%\RNotes\drafts.json`; saving creates the note in the folder picked. Rejected: a silent default folder, which puts notes where nobody chose.
Files and interfaces: `session/` (`session_load_drafts`, `session_save_drafts([{id,text,cursor}])`); capability `dialog:allow-save`; `ui/src/` (`App`, `Main`, `start/`, `files/library.ts`); PRD, ux-flows. Engine and contract unchanged.
Look: the Start screen goes. With no folder, the left panel says so, with "Open folder" and the recent folders. Untitled notes are ordinary tabs.
Risks: unsaved text has no folder to recover from, so drafts are written in one step and a damaged file is never overwritten; a huge folder picked at save (Documents, `C:\`) is slow to load.
Assumptions (my call): Ctrl+N always makes an untitled note (the name box goes); the last folder still reopens; an existing note is never replaced from "Save as".
Acceptance criteria:
- [ ] Start with no usable folder (first run, missing or unreadable) -> an empty "Untitled" note takes typing; no dialog; a folder problem shows only at the left.
- [ ] Ctrl+S on an untitled note -> Windows "Save as"; after Save the `.md` file holds the text, its folder is listed and the tab has its name. Cancel -> nothing changes.
- [ ] Close or kill the app with untitled notes, start it again -> they are back with their text (at most the last second lost).
- [ ] Close an untitled tab with text -> "Save", "Don't save" or "Cancel"; an empty one just closes.
- [ ] "Save as" onto an existing name, or a write that fails -> the old file is unchanged, the draft stays, a message says why.
