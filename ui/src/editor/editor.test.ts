import { redo, undo } from "@codemirror/commands";
import type { Transaction } from "@codemirror/state";
import { type EditorView, keymap } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { marks } from "./decorate";
import { createState, noteShelf } from "./state";
import { zoomed } from "./zoom";

const sample = `---
title: A
tags: [x]
---
# Title
## Sub

- [ ] task with **bold**, *slant*, \`code\` and [[Other note]]
  - nested [site](https://example.com)
1. first
> quoted
> - in quote

\`\`\`
# not a heading [[not a link]]
\`\`\`

| a | b |
|---|---|
`;

/** Every decorated piece as "class:text", with all marks shown; line classes as "class:whole line". */
function found(text: string) {
  const state = createState(text).update({ selection: { anchor: 0, head: text.length } }).state;
  const out: string[] = [];
  marks(state).between(0, state.doc.length, (from, to, deco) => {
    const range = from === to ? state.doc.lineAt(from).text : state.sliceDoc(from, to);
    out.push(`${deco.spec.class ?? deco.spec.attributes.class}:${range}`);
  });
  return out;
}

it("highlighting_keeps_text", () => {
  const text = `${sample}\ttab, trailing  \n`;
  const state = createState(text);
  marks(state);
  expect(state.sliceDoc()).toBe(text);
});

it("marks each kind of source", () => {
  const got = found(sample);
  for (const piece of [
    "cm-front:---",
    "cm-front:title: A",
    "cm-h1:# Title",
    "cm-h2:## Sub",
    "cm-hang:# ",
    "cm-hang:## ",
    "cm-hang:- [ ] ",
    "cm-hang:1. ",
    "cm-hang:> ",
    "cm-hang:> - ",
    "cm-mark:**",
    "cm-strong:**bold**",
    "cm-em:*slant*",
    "cm-code:`code`",
    "cm-wikilink:Other note",
    "cm-mark:[[",
    "cm-link:site",
    "cm-codeblock:# not a heading [[not a link]]",
    "cm-table:| a | b |",
  ])
    expect(got).toContain(piece);
});

it("leaves front matter and code alone", () => {
  const got = found(sample);
  expect(got).not.toContain("cm-h2:tags: [x]");
  expect(got).not.toContain("cm-wikilink:not a link");
  expect(got.filter((p) => p.startsWith("cm-h1:"))).toEqual(["cm-h1:# Title"]);
});

describe("wide_mark_is_not_hung", () => {
  const hung = (line: string) => found(line).some((p) => p.startsWith("cm-hang:"));

  it.each(["- item", "###### six", "99. item", "> > quote"])("hangs %s", (line) => {
    expect(hung(line)).toBe(true);
  });

  it.each(["123456789. item", "> > > > > > deep"])("keeps %s in the line", (line) => {
    expect(hung(line)).toBe(false);
    expect(found(line).some((p) => p.startsWith("cm-mark:"))).toBe(true);
  });
});

it("keeps undo history per note", () => {
  const shelf = noteShelf();
  let a = shelf.show("a.md", "one")!.state;
  a = a.update({ changes: { from: 3, insert: " more" }, userEvent: "input.type" }).state;
  let b = shelf.show("b.md", "two", { state: a })!.state;
  expect(undo({ state: b, dispatch: () => {} })).toBe(false);
  a = shelf.show("a.md", "ignored: already open", { state: b })!.state;
  expect(a.sliceDoc()).toBe("one more");
  undo({ state: a, dispatch: (tr) => (a = tr.state) });
  expect(a.sliceDoc()).toBe("one");
  redo({ state: a, dispatch: (tr) => (a = tr.state) });
  expect(a.sliceDoc()).toBe("one more");
});

it("a_closed_note_is_forgotten_and_a_restored_one_gets_its_caret", () => {
  const shelf = noteShelf();
  const a = shelf.show("a.md", "one", undefined, 2)!;
  expect(a.state.selection.main.head).toBe(2);
  // Already on screen: nothing to do.
  expect(shelf.show("a.md", "one", a)).toBeUndefined();
  expect(shelf.caret("a.md", a.state)).toBe(2);
  const b = shelf.show("b.md", "two", a, 99)!;
  expect(b.state.selection.main.head).toBe(3);
  expect(shelf.caret("a.md", b.state)).toBe(2);
  expect(shelf.caret("never.md", b.state)).toBeUndefined();
  shelf.forget("b.md");
  // The closed note is still in the view; it must not come back.
  expect(shelf.show("b.md", "new text", b)!.state.sliceDoc()).toBe("new text");
  expect(shelf.caret("a.md", b.state)).toBe(2);
});

it("zooms in steps, stops at the ends and resets", () => {
  expect(zoomed(1, "in")).toBe(1.1);
  expect(zoomed(1, "out")).toBe(0.9);
  expect(zoomed(2, "in")).toBe(2);
  expect(zoomed(0.7, "out")).toBe(0.7);
  expect(zoomed(1.5, "reset")).toBe(1);
});

it("reload_clears_undo", () => {
  const shelf = noteShelf();
  const a = shelf.show("a.md", "one\n")!.state;
  const typed = a.update({ changes: { from: 0, insert: "x" }, selection: { anchor: 1 } }).state;
  const reloaded = shelf.reload("a.md", "theirs\n", typed)!;
  expect(reloaded.doc.toString()).toBe("theirs\n");
  expect(reloaded.selection.main.head).toBe(1);
  expect(undo({ state: reloaded, dispatch: () => {} })).toBe(false);
  // A note that is not on screen starts again from the new text too.
  shelf.show("b.md", "bee\n", { state: reloaded });
  expect(shelf.reload("a.md", "newer\n", reloaded)).toBeUndefined();
  expect(shelf.show("a.md", "newer\n")!.state.doc.toString()).toBe("newer\n");
});

it("a_note_moved_to_a_copy_keeps_its_undo", () => {
  const shelf = noteShelf();
  const a = shelf.show("a.md", "one\n")!.state;
  shelf.show("b.md", "bee\n", { state: a });
  shelf.rename("a.md", "a (my copy).md");
  expect(shelf.show("a (my copy).md", "ignored")!.state).toBe(a);
  shelf.rename("a (my copy).md", "c.md");
  expect(shelf.current).toBe("c.md");
});

it("a_read_only_note_takes_no_typing", () => {
  const shelf = noteShelf();
  expect(shelf.show("a.md", "one\n", undefined, 0, true)!.state.readOnly).toBe(true);
});

it("zoom_from_an_odd_remembered_value_steps_to_a_neighbour", () => {
  expect([zoomed(1.3, "in"), zoomed(1.3, "out")]).toEqual([1.5, 1.25]);
});

it("tab_indents_and_stays_in_the_note", () => {
  let state = createState("- item");
  /** True if the note used the key, false if the browser gets it and moves the focus. */
  const tab = (shift = false) => {
    const binding = state.facet(keymap).flat().find((b) => b.key === "Tab");
    const run = shift ? binding?.shift : binding?.run;
    const view = { state, dispatch: (tr: Transaction) => (state = tr.state) };
    return run?.(view as unknown as EditorView) ?? false;
  };
  expect(tab()).toBe(true);
  expect(state.sliceDoc()).toBe("  - item");
  expect(tab(true)).toBe(true);
  expect(state.sliceDoc()).toBe("- item");
  // A read-only note must not trap the keyboard.
  state = noteShelf().show("b.md", "two", undefined, 0, true)!.state;
  expect(tab()).toBe(false);
});

it("strikethrough_leaves_its_marks_readable", () => {
  const got = found("~~gone **far**~~ and ~~**bold**~~\n");
  expect(got.filter((piece) => piece.startsWith("cm-strike:"))).toEqual(["cm-strike:gone **far**", "cm-strike:**bold**"]);
  expect(got.filter((piece) => piece === "cm-mark:~~")).toHaveLength(4);
});

describe("with_no_saved_position_typing_cannot_break_the_front_matter_or_title", () => {
  const opened = (text: string, saved?: number) => noteShelf().show("a.md", text, undefined, saved)!;
  const head = (text: string, saved?: number) => opened(text, saved).state.selection.main.head;

  it.each([
    ["front matter and title", "---\ntags: x\n---\n# Title\n\nBody\n", 24],
    ["a blank line before the title", "---\na: 1\n---\n\n# Title\nBody\n", 22],
    ["title only", "# Title\n", 8],
    ["front matter only", "---\na: 1\n---\nBody\n", 13],
    ["a title with nothing under it", "# Title", 7],
    ["neither", "Body\n## Part\n", 0],
    ["an unclosed fence", "---\nBody\n", 0],
  ])("%s", (_, text, at) => {
    expect(head(text, 0)).toBe(at);
    expect(head(text)).toBe(at);
  });

  it("keeps a saved position and scrolls to it", () => {
    expect(head("# Title\nBody\n", 3)).toBe(3);
    expect(opened("# Title\nBody\n", 3).scroll).toBeDefined();
    // With none, the note opens at its top.
    expect(opened("# Title\nBody\n", 0).scroll).toBeUndefined();
  });
});
