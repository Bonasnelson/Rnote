# Plan: formatting toolbar
Spec: `docs/specs/2026-12-23-format-toolbar.md`

Shared shape, in `ui/src/editor/format.ts`:

    type Format = "bold" | "italic" | "strike" | "h1" | "h2" | "h3" | "bullets" | "numbers" | "tasks" | "link" | "table" | "clear";
    format(state: EditorState, what: Format): TransactionSpec | null
    applyFormat(view: EditorView, what: Format): boolean
    formatKeymap: KeyBinding[]

`format` returns null when the state is read-only or the selection touches front matter or a code block. Every change is one isolated undo step.

- [x] 1. Bold, italic and strikethrough
  Files: `ui/src/editor/format.ts`, `ui/src/editor/format.test.ts`
  Rules: no selection uses the word at the caret; with no word there, an empty pair is added with the caret inside, and pressing again removes it. Several lines are wrapped one by one, after their heading, list or quote mark. A selection inside an existing span of the same kind (also `_` and `__`) removes that span's marks.
  Test: `inline_marks_toggle` (on, off, word at caret, `*` inside `**`, several lines), `inline_marks_stay_clean` (spaces at the ends, partial overlap, inline code), `locked_text_is_not_touched` (front matter, fenced code, read-only).
  Verify: `npx vitest run ui/src/editor/format.test.ts` -> all pass
  Done: `npx vitest run ui/src/editor/format.test.ts` -> 13 passed

- [x] 2. Headings and lists
  Files: `ui/src/editor/format.ts`, `ui/src/editor/format.test.ts`
  Rules: every touched line gets the mark in place of its old one; if all have it already it is removed. Quote marks and list indentation stay. Numbers count from 1 at each level. Blank lines are skipped unless the only line. Table rows and horizontal rules are left alone.
  Test: `line_marks_replace_and_toggle` (H1 to H3, the three lists, mixed lines, numbering), `line_marks_skip_what_would_break` (table row, rule, setext heading loses its underline, selection ending at a line start).
  Verify: `npx vitest run ui/src/editor/format.test.ts` -> all pass
  Done: `npx vitest run ui/src/editor/format.test.ts` -> 13 passed

- [x] 3. Link, table and clear formatting
  Files: `ui/src/editor/format.ts`, `ui/src/editor/format.test.ts`
  Rules: Link makes `[text](url)` with `url` selected; a selected web address becomes the address, with `text` selected; inside a link it removes the link and keeps the words; across lines or in a `[[note link]]` it does nothing. Table adds a 2 by 2 table (header row and one row) after the current line, with blank lines around it, caret in the first cell. Clear works on the whole touched lines and leaves images, `[[note links]]`, code and tables alone.
  Test: `link_wraps_and_unwraps`, `table_goes_on_its_own_lines` (middle of text, empty note, last line), `clear_keeps_the_words`.
  Verify: `npx vitest run ui/src/editor/format.test.ts` -> all pass
  Done: `npx vitest run ui/src/editor/format.test.ts` -> 13 passed

- [x] 4. Shortcuts and menu
  Files: `ui/src/editor/format.ts`, `ui/src/editor/state.ts`, `ui/src/editor/Editor.svelte`, `ui/src/Main.svelte`, `ui/src/editor/format.test.ts`, `docs/ux-flows.md`
  Change: `formatKeymap` (Mod-b, Mod-i, Mod-k) goes before `defaultKeymap`, so Ctrl+I no longer selects the parent block. `Editor.svelte` exports `format(what)`, which does nothing while an input method is composing and returns focus to the note. Menu gets Bold, Italic and Link; their keys join `editorKeys` so they never run twice. The three keys are added to the shortcut table.
  Test: `shortcuts_win_over_defaults` (the first binding for each key changes the text; while composing nothing changes).
  Verify: `npm test` and `npm run check` -> all pass, 0 errors
  Done: `npm test` -> 107 passed; `npm run check` -> 207 files, 0 errors

- [x] 5. Toolbar
  Files: `ui/src/editor/Toolbar.svelte`, `ui/src/theme/icons.ts`, `ui/src/Main.svelte`, `ui/src/keys.ts`, `ui/src/layout/Layout.svelte`, `ui/src/keys.test.ts`, `DESIGN.md`, `docs/requirements/PRD.md`
  Change: one row above the problem bars while a note is open: Heading menu, List menu, Bold, Italic, Strikethrough, Link, Table, Clear formatting. Each button has a name and tooltip; the two menus use `Menu.svelte`. A press keeps the note's selection. Buttons are disabled when the note is read-only. It is a `toolbar` with arrow keys and one Tab stop, and a new F6 area before `problem` and `note`. It wraps in narrow windows. "No toolbar" in `DESIGN.md` is replaced.
  Test: `f6_reaches_the_toolbar`; layout and clicks are checked in the browser.
  Verify: `npm test`, `npm run check`, `npm run build` -> pass; in the browser at 1440 by 900, 720 by 480 and 360 by 640, both themes: every button changes the text, Ctrl+Z takes it back, the keyboard path works, no sideways scroll, no console errors.
  Done: `npm test` -> 110 passed; `npm run check` -> 0 errors; `npm run build` -> built; headless Edge at three sizes, both themes -> every button changes the text and undoes, keyboard path works, no sideways scroll, no console errors (missing favicon only). Not checked in the desktop window.

## Review focus
- A double-click selects a word with its trailing space -> the marks hug the word; tested in task 1.
- A selection that half covers bold text -> one clean bold span, never nested marks; tested in task 1.
- A heading or list button on a table row or an underlined (setext) heading -> nothing breaks; tested in task 2.
- Clear formatting on a line with an image or a note link -> both stay; tested in task 3.
- A key pressed while an input method is composing -> nothing is inserted; tested in task 4.
