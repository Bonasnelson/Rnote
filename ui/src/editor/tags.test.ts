import { undo } from "@codemirror/commands";
import { EditorState, type TransactionSpec } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { readTags } from "../engine/tags";
import { createState } from "./state";
import { addTag, nameError, removeTag } from "./tags";

const load = (text: string, locked = false) => createState(text, EditorState.readOnly.of(locked));
const front = (lines: string) => `---\n${lines}\n---\nBody\n`;

/** The text after the change, or "unchanged" if there is none. */
function after(text: string, how: typeof addTag, name: string, locked = false) {
  const state = load(text, locked);
  const change = how(state, name);
  return change ? state.update(change).state.doc.toString() : "unchanged";
}
const add = (text: string, name = "work") => after(text, addTag, name);
const remove = (text: string, name: string) => after(text, removeTag, name);

describe("adding a tag", () => {
  it("makes front matter for a note without one", () => {
    expect(add("Body\n")).toBe("---\ntags: [work]\n---\nBody\n");
    expect(add("")).toBe("---\ntags: [work]\n---\n");
    expect(add("---\nno end")).toBe("---\ntags: [work]\n---\n---\nno end");
  });

  it.each([
    ['title: "x"  # keep', 'title: "x"  # keep\ntags: [work]'],
    ["tags: [a,  'b']\nz: 1", "tags: [a,  'b', work]\nz: 1"],
    ["tags: []", "tags: [work]"],
    ["tags:", "tags: [work]"],
    ["tags: null\nz: 1", "tags: [work]\nz: 1"],
    ["tags: a", "tags: [a, work]"],
    ['Tags: "#a"', 'Tags: ["#a", work]'],
    ["tags:\n  - a\nz: 1", "tags:\n  - a\n  - work\nz: 1"],
    ["tags:\n- a", "tags:\n- a\n- work"],
  ])("changes only the entry of %j", (before, expected) => {
    expect(add(front(before))).toBe(front(expected));
  });

  it("quotes a name YAML would not read as text", () => {
    expect(add(front("tags: []"), "true")).toBe(front('tags: ["true"]'));
    expect(add(front("tags: []"), "2024-plan")).toBe(front('tags: ["2024-plan"]'));
    expect(add(front("tags: []"), "-x")).toBe(front('tags: ["-x"]'));
  });

  it("does nothing for a tag already there, a bad name, an odd form or a locked note", () => {
    expect(add(front("tags: [Work]"))).toBe("unchanged");
    expect(add("Body", "two words")).toBe("unchanged");
    expect(add(front("tags: a, b"))).toBe("unchanged");
    expect(after("Body", addTag, "work", true)).toBe("unchanged");
  });

  it("keeps a caret at the start of the text out of the new front matter", () => {
    const state = load("Body");
    const next = state.update(addTag(state, "work") as TransactionSpec).state;
    expect(next.doc.sliceString(next.selection.main.head)).toBe("Body");
  });

  it("is undone alone, in one step", () => {
    let state = load("Body").update({ changes: { from: 4, insert: "!" }, userEvent: "input.type" }).state;
    state = state.update(addTag(state, "work")!).state;
    const view = { get state() { return state; }, dispatch: (change: { state: EditorState }) => (state = change.state) };
    undo(view as unknown as EditorView);
    expect(state.doc.toString()).toBe("Body!");
  });
});

describe("removing a tag", () => {
  it.each([
    ["tags: [a, b, c]", "a", "tags: [b, c]"],
    ["tags: [a, b, c]", "b", "tags: [a, c]"],
    ["tags: [a, b, c]", "c", "tags: [a, b]"],
    ["tags: [Work, x, work]", "WORK", "tags: [x]"],
    ["tags:\n  - a\n  - b\nz: 1", "a", "tags:\n  - b\nz: 1"],
    ["tags:\n  - a\n  - b", "b", "tags:\n  - a"],
    ["tags: [a]\nz: 1", "a", "z: 1"],
    ["# mine\ntags: a", "a", "# mine"],
    ["z: 1\ntags:\n  - a", "a", "z: 1"],
  ])("takes it out of %j", (before, name, expected) => {
    expect(remove(front(before), name)).toBe(front(expected));
  });

  it("removes a front matter it empties", () => {
    expect(remove(front("tags:\n  - a"), "a")).toBe("Body\n");
    expect(remove("---\ntags: a\n---", "a")).toBe("");
  });

  it("does nothing for a tag not there, an odd form or a locked note", () => {
    expect(remove(front("tags: [a]"), "b")).toBe("unchanged");
    expect(remove("Body", "a")).toBe("unchanged");
    expect(remove(front("tags: a, b"), "a")).toBe("unchanged");
    expect(after(front("tags: [a]"), removeTag, "a", true)).toBe("unchanged");
  });
});

it("takes nothing from a form it does not understand, as the engine does", () => {
  for (const lines of [
    "tags: [", "tags: [a,\n  b]", "tags: [a,]", "tags: a, b", "tags: a b", "tags: *all", "tags: &all [a]",
    "tags: [a] # why", "tags: >\n  a", "tags: a\n  b", "tags:\n  a: 1", "tags:\n  - a\n\n  - b",
    "tags:\n  # why\n  - a", "tags:\n  - a\n    - b", "tags:\n  - a\n- b", "tags:\n  - #a", "tags:\n  -",
    "tags: [my tag]", "tags: [2024]", "tags: [a]\ntags: [b]",
  ]) {
    expect(readTags(front(lines)), lines).toEqual({ tags: [], editable: false });
  }
  expect(readTags(front("tags: [Été, été, a-b_c/d]"))).toEqual({ tags: ["Été", "a-b_c/d"], editable: true });
});

it("says why a name is refused", () => {
  expect(nameError("work/2024_a-b")).toBeNull();
  expect(nameError("")).toBe("Give the tag a name.");
  expect(nameError("two words")).toBe("A tag name cannot have spaces.");
  expect(nameError("a#b")).toBe("A tag name can use letters, digits, - _ and /.");
  expect(nameError("2024")).toBe("A tag name cannot be only digits.");
});
