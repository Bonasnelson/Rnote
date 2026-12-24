import { undo } from "@codemirror/commands";
import { EditorState, type TransactionSpec } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { at, finder, found, replaceAll, replaceOne, setFind, step } from "./find";
import { createState } from "./state";

function searching(doc: string, text: string, caseSensitive = false, locked = false) {
  const state = createState(doc, [finder, EditorState.readOnly.of(locked)]);
  return state.update({ effects: setFind.of({ text, caseSensitive }) }).state;
}
const apply = (state: EditorState, spec: TransactionSpec | undefined) => (spec ? state.update(spec).state : state);
const selected = (state: EditorState) => state.sliceDoc(state.selection.main.from, state.selection.main.to);

describe("finding", () => {
  it("counts matches, ignoring case unless asked", () => {
    expect(found(searching("One one ONE", "one"))).toHaveLength(3);
    expect(found(searching("One one ONE", "one", true))).toHaveLength(1);
  });

  it("takes the text as written", () => {
    expect(found(searching("a.c abc \\n", "a.c"))).toHaveLength(1);
    expect(found(searching("a\nb \\n", "\\n"))).toEqual([{ from: 4, to: 6 }]);
  });

  it("finds nothing without a query", () => {
    expect(found(searching("abc", ""))).toEqual([]);
    expect(found(createState("abc", finder))).toEqual([]);
  });

  it("moves forwards and backwards and goes round", () => {
    let state = searching("ab ab ab", "ab");
    expect(at(state)).toBe(-1);
    for (const n of [0, 1, 2, 0]) {
      state = apply(state, step(state, 1));
      expect(at(state)).toBe(n);
    }
    state = apply(state, step(state, -1));
    expect(at(state)).toBe(2);
    expect(selected(state)).toBe("ab");
  });

  it("stays on the match under the caret while the query grows", () => {
    let state = searching("abc abd", "ab");
    state = apply(state, step(state, 1));
    state = state.update({ effects: setFind.of({ text: "abc", caseSensitive: false }) }).state;
    state = apply(state, step(state, 1, true));
    expect(at(state)).toBe(0);
  });

  it("has nowhere to go without a match", () => {
    expect(step(searching("abc", "z"), 1)).toBeUndefined();
  });
});

describe("replacing", () => {
  it("first selects, then replaces one and moves on", () => {
    let state = searching("cat cat", "cat");
    state = apply(state, replaceOne(state, "catalog"));
    expect(state.doc.toString()).toBe("cat cat");
    state = apply(state, replaceOne(state, "catalog"));
    expect(state.doc.toString()).toBe("catalog cat");
    // Not the "cat" inside what was just written.
    expect(state.selection.main.from).toBe(8);
  });

  it("replaces all as one undo step", () => {
    let state = searching("a b a", "a");
    state = apply(state, replaceAll(state, "x"));
    expect(state.doc.toString()).toBe("x b x");
    undo({ state, dispatch: (tr) => (state = tr.state) });
    expect(state.doc.toString()).toBe("a b a");
  });

  it("changes nothing in a note that cannot be written", () => {
    const state = searching("a b a", "a", false, true);
    expect(replaceAll(state, "x")).toBeUndefined();
    expect(replaceOne(state, "x")).toBeUndefined();
  });
});
