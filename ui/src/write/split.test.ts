import { EditorState, Transaction } from "@codemirror/state";
import { describe, expect, test } from "vitest";
import { mirrored } from "./split";

describe("mirrored", () => {
  test("an edit on either side leaves both views with the same text", () => {
    let one = EditorState.create({ doc: "alpha\nbeta\n" });
    let two = EditorState.create({ doc: "alpha\nbeta\n" });

    const typed = one.update({ changes: { from: 5, insert: "!" }, userEvent: "input.type" });
    one = typed.state;
    const carried = two.update(mirrored(typed)!);
    two = carried.state;
    expect(two.doc.toString()).toBe("alpha!\nbeta\n");
    expect(carried.annotation(Transaction.userEvent)).toBe("input.type");

    const removed = two.update({ changes: { from: 0, to: 7 } });
    two = removed.state;
    one = one.update(mirrored(removed)!).state;
    expect(one.doc.toString()).toBe("beta\n");
    expect(two.doc.toString()).toBe("beta\n");
  });

  test("a carried change is not sent back, and moving the caret sends nothing", () => {
    const state = EditorState.create({ doc: "alpha" });
    const carried = state.update(mirrored(state.update({ changes: { from: 0, insert: "x" } }))!);
    expect(mirrored(carried)).toBeNull();
    expect(mirrored(state.update({ selection: { anchor: 2 } }))).toBeNull();
  });
});
