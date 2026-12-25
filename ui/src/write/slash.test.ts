import { CompletionContext } from "@codemirror/autocomplete";
import type { TransactionSpec } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { createState } from "../editor/state";
import { slashSource } from "./slash";

/** What is offered with the caret where `|` stands. */
function offered(marked: string) {
  const pos = marked.indexOf("|");
  const state = createState(marked.replace("|", ""));
  return slashSource(new CompletionContext(state, pos, false));
}
/** The note after choosing `label`, with `|` at the caret. */
function chosen(marked: string, label: string) {
  const pos = marked.indexOf("|");
  // Enough of a view for a command: there is no page in these tests.
  const fake = {
    state: createState(marked.replace("|", "")),
    composing: false,
    dispatch(spec: TransactionSpec) {
      fake.state = fake.state.update(spec).state;
    },
  };
  const view = fake as unknown as EditorView;
  view.dispatch({ selection: { anchor: pos } });
  const found = slashSource(new CompletionContext(view.state, pos, false))!;
  const option = found.options.find((one) => one.label === label)!;
  (option.apply as (view: EditorView, option: unknown, from: number, to: number) => void)(view, option, found.from, pos);
  const at = view.state.selection.main.head;
  const text = view.state.doc.toString();
  return `${text.slice(0, at)}|${text.slice(at)}`;
}

describe("the slash menu", () => {
  it("opens on a slash at the start of a line, or before a word", () => {
    expect(offered("/|")!.options.map((one) => one.label)).toContain("Table");
    expect(offered("text\n- /|")).not.toBeNull();
    expect(offered("some /he|")!.options[0]!.label).toBe("Heading 1");
  });

  it("stays away from paths, sums, code and front matter", () => {
    for (const marked of ["and/or|", "1 / |", "a /|", "http://x|", "```\n/|\n```", "`/|`", "---\ntitle: /|\n---"]) {
      expect(offered(marked), marked).toBeNull();
    }
  });

  it("writes what was chosen in place of the slash", () => {
    expect(chosen("one\n\n/|", "Heading 2")).toBe("one\n\n## |");
    expect(chosen("/|", "Code block")).toBe("```|\n\n```");
    expect(chosen("text /for|", "Formula")).toBe("text $|$");
    expect(chosen("text\n/|", "Divider")).toBe("text\n\n---\n|");
  });
});

describe("table commands", () => {
  it("offers sorting only inside a table", () => {
    // A table has bars of its own, so `^` marks the caret here.
    const at = (marked: string) => slashSource(new CompletionContext(createState(marked.replace("^", "")), marked.indexOf("^"), false));
    expect(at("| a |\n| - |\n| x /so^ |\n")!.options.map((one) => one.label)).toEqual(["Sort rows A to Z", "Sort rows Z to A"]);
    expect(at("text /sort^")).toBeNull();
  });
});
