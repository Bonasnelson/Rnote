import { EditorState } from "@codemirror/state";
import { describe, expect, test } from "vitest";
import { placed } from "./template";

/** The note after the template goes in at `^`, with `^` where the caret ends up. */
function put(marked: string, template: string) {
  const at = marked.indexOf("^");
  const state = EditorState.create({ doc: marked.replace("^", ""), selection: { anchor: at } });
  const next = state.update(placed(state, template, "Kickoff", "2026-03-04")).state;
  const text = next.doc.toString();
  const head = next.selection.main.head;
  return text.slice(0, head) + "^" + text.slice(head);
}

describe("placed", () => {
  test("fills the title and date, and puts the caret where the template asks", () => {
    expect(put("^", "# {{title}}\n\n{{date}}: {{cursor}}\n\n{{title}} ends.\n")).toBe("# Kickoff\n\n2026-03-04: ^\n\nKickoff ends.\n");
    expect(put("^", "Plain {{other}}")).toBe("Plain {{other}}\n^");
  });

  test("goes in on lines of its own without disturbing the text round it", () => {
    expect(put("before^after", "X")).toBe("before\n\nX\n^\nafter");
    expect(put("before\n\n^", "X")).toBe("before\n\nX\n^");
  });

  test("front matter is kept only at the top of a note that has none", () => {
    const template = "---\ntype: meeting\n---\nBody\n";
    expect(put("^", template)).toBe("---\ntype: meeting\n---\nBody\n^");
    expect(put("Intro\n\n^", template)).toBe("Intro\n\nBody\n^");
    // Never above the front matter a note already has, which would stop being front matter.
    expect(put("^---\ntags: a\n---\n", template)).toBe("---\ntags: a\n---\n\nBody\n^");
  });
});
