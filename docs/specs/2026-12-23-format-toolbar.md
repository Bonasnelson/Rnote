# Formatting toolbar
Goal: a writer styles a note without knowing Markdown syntax.
Non-goals: hiding the marks (rich text); colours, fonts or underline; editing table cells.
Approach: buttons add or remove Markdown marks in the source editor. Rich text was rejected: it replaces the editor and puts note files at risk.
Files and interfaces: new `ui/src/editor/format.ts` (editor state and command -> change, no DOM, tested) and `editor/Toolbar.svelte`; `Editor.svelte` runs a command; `Main.svelte`, `theme/icons.ts`, `DESIGN.md`, `docs/ux-flows.md`. No new dependency.
Look: one row under the tabs, above the problem bars, on `panel`; named icon buttons; the heading and list menus reuse `Menu.svelte`. Replaces "No toolbar" in `DESIGN.md`.
Risks: a press rewrites the user's text, so each press is one undo step and never touches front matter or code blocks; Ctrl+I must override the editor's own binding.
Assumptions (my call): Bold, Italic and Link also go in the Menu, the rest are on the toolbar only; with no selection the word at the caret is used; bold, italic and strikethrough wrap each selected line separately; Clear formatting leaves `[[note links]]` alone; the toolbar is hidden with no note open.
Acceptance criteria:
- [ ] Select text, press B, I or S -> marks wrap it; press again -> gone. Ctrl+B, Ctrl+I and Ctrl+K do bold, italic and link.
- [ ] Choose H1 to H3 or a list kind (bullets, numbers, tasks) -> every selected line gets it, replacing the old mark; the same again removes it.
- [ ] Link -> `[text](url)` with `url` selected; Table -> a blank 2x2 table on its own lines.
- [ ] Clear formatting -> heading, list, quote, bold, italic, strikethrough and link marks go, the words stay.
- [ ] In front matter, a code block or a read-only note -> nothing changes; one Ctrl+Z undoes any press.
- [ ] Keyboard only: Tab reaches the toolbar, arrows move, Enter applies and focus returns to the note; the row fits at 720px wide and wraps below that.
