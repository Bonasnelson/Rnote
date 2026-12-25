import type { TransactionSpec } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { createState } from "../editor/state";
import { blockAt, blocks, duplicated, moved, removed } from "./blocks";

const texts = (doc: string) => {
  const state = createState(doc);
  return blocks(state).map((block) => state.sliceDoc(block.from, block.to));
};
const after = (doc: string, change: (state: ReturnType<typeof createState>) => TransactionSpec | null) => {
  const state = createState(doc);
  const spec = change(state);
  return spec ? state.update(spec).state.doc.toString() : null;
};

const note = `---
title: x
---

# Head

Some words
over two lines.

- one
  - inside
- two

| a | b |
|---|---|
| 1 | 2 |

\`\`\`js
let a;

let b;
\`\`\`
`;

describe("blocks", () => {
  it("are headings, paragraphs, list items, tables and code, without the front matter", () => {
    expect(texts(note)).toEqual(["# Head", "Some words\nover two lines.", "- one\n  - inside", "- two", "| a | b |\n|---|---|\n| 1 | 2 |", "```js\nlet a;\n\nlet b;\n```"]);
  });

  it("finds the block at a place in the text", () => {
    const state = createState(note);
    const found = blocks(state);
    expect(blockAt(found, note.indexOf("over"))).toBe(1);
    expect(blockAt(found, 0)).toBe(0);
    expect(blockAt(found, note.length)).toBe(5);
  });

  it("leaves a fence that never closes where it is", () => {
    expect(texts("a\n\n```\nrest\n\nmore")).toEqual(["a"]);
  });
});

describe("moving a block", () => {
  it("keeps the front matter, the blank lines and the end of the file", () => {
    const moves = after(note, (state) => moved(state, 0, 2))!;
    expect(moves).toBe(note.replace("# Head\n\nSome words\nover two lines.", "Some words\nover two lines.\n\n# Head"));
    expect(after(moves, (state) => moved(state, 1, 0))).toBe(note);
  });

  it("swaps list items without loosening the list", () => {
    expect(after("- a\n- b\n- c\n\nend\n", (state) => moved(state, 1, 0))).toBe("- b\n- a\n- c\n\nend\n");
    expect(after("- a\n- b\n\nend\n", (state) => moved(state, 2, 0))).toBe("end\n\n- a\n- b\n");
  });

  it("adds a blank line where two blocks would run into one", () => {
    expect(after("# A\ntext\n\nlast", (state) => moved(state, 2, 1))).toBe("# A\n\nlast\n\ntext");
    expect(after("- a\n- b\n\npara", (state) => moved(state, 2, 1))).toBe("- a\n\npara\n\n- b");
  });

  it("does nothing when the block would stay", () => {
    expect(after("a\n\nb", (state) => moved(state, 0, 0))).toBeNull();
    expect(after("a\n\nb", (state) => moved(state, 0, 1))).toBeNull();
    expect(after("a\n\nb", (state) => moved(state, 0, 3))).toBeNull();
    expect(after("a\n\nb", (state) => moved(state, -1, 0))).toBeNull();
  });

  it("takes the caret with it", () => {
    const state = createState("first\n\nsecond", []);
    const at = state.update({ selection: { anchor: 3 } }).state;
    const next = at.update(moved(at, 0, 2)!).state;
    expect(next.selection.main.head).toBe("second\n\nfir".length);
  });
});

describe("duplicating and deleting a block", () => {
  it("copies it below", () => {
    expect(after("a\n\nb", (state) => duplicated(state, 0))).toBe("a\n\na\n\nb");
    expect(after("- a\n- b", (state) => duplicated(state, 1))).toBe("- a\n- b\n- b");
  });

  it("removes it and one gap", () => {
    expect(after("a\n\nb\n\nc\n", (state) => removed(state, 1))).toBe("a\n\nc\n");
    expect(after("a\n\nb\n\nc\n", (state) => removed(state, 0))).toBe("b\n\nc\n");
    expect(after("a\n\nb\n\nc\n", (state) => removed(state, 2))).toBe("a\n\nb\n");
    expect(after("- a\n- b\n\nend", (state) => removed(state, 1))).toBe("- a\n\nend");
    expect(after("---\nt: 1\n---\nonly\n", (state) => removed(state, 0))).toBe("---\nt: 1\n---\n\n");
  });
});
