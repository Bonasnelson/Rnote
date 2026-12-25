import { EditorState } from "@codemirror/state";
import { expect, test } from "vitest";
import { changeFor, linkAtEnd } from "./logic";

const state = (doc: string) => EditorState.create({ doc });
const taken = (doc: string) => ({ at: "a.md", doc: state(doc).doc, from: 4, to: 7, text: "two" });
const after = (doc: string, spec: ReturnType<typeof changeFor>) => state(doc).update(spec!).newDoc.toString();

test("replaces the selection or adds below its line, only in an unchanged note", () => {
  const doc = "one two three\nend";
  expect(after(doc, changeFor(state(doc), taken(doc), "2", "replace"))).toBe("one 2 three\nend");
  expect(after(doc, changeFor(state(doc), taken(doc), "2", "below"))).toBe("one two three\n\n2\nend");
  expect(changeFor(state("one two there\nend"), taken(doc), "2", "replace")).toBeNull();
});

test("adds a link on its own line at the end", () => {
  for (const [doc, want] of [["", "[[B]]\n"], ["a", "a\n[[B]]\n"], ["a\n", "a\n[[B]]\n"]] as const)
    expect(state(doc).update(linkAtEnd(state(doc), "B")).newDoc.toString()).toBe(want);
});
