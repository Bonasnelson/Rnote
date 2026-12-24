import { undo } from "@codemirror/commands";
import { EditorSelection, EditorState, type Extension, type Transaction } from "@codemirror/state";
import { type DecorationSet, EditorView, keymap } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { marks, toggleTask } from "./decorate";
import { finder, setFind, step } from "./find";
import { attend } from "./shown";
import { createState, noteShelf } from "./state";

/** What a widget draws, as text. */
function seen({ text, box = null }: { text?: string; box?: boolean | null }): string {
  if (text === undefined) return "🖼";
  return text + (box === null ? "" : box ? "☑ " : "☐ ");
}

/** The note as the reader sees it: hidden source left out, what stands in for it put in. */
function drawn(state: EditorState): string {
  const pieces: { from: number; to: number; text: string; cell?: "open" | "close"; width?: number }[] = [];
  const sets = state.facet(EditorView.decorations).filter((set): set is DecorationSet => typeof set !== "function");
  for (const set of [marks(state), ...sets])
    set.between(0, state.doc.length, (from, to, deco) => {
      const { widget, class: cls, attributes } = deco.spec;
      const size = (name: string) => Number(new RegExp(`--${name}: ([\\d.]+)`).exec(attributes?.style)?.[1]);
      const width = size("width") - size("lead");
      if (cls === "cm-cell") pieces.push({ from, to: from, text: "", cell: "open" }, { from: to, to, text: "", cell: "close", width });
      if (cls === "cm-empty") pieces.push({ from, to: from, text: " ".repeat(width) });
      if (from === to && !widget) return;
      if (deco.point) pieces.push({ from, to, text: widget ? seen(widget) : "" });
    });
  let out = "";
  let at = 0;
  let cell = 0;
  for (const piece of pieces.sort((a, b) => a.from - b.from || a.to - b.to)) {
    out += state.sliceDoc(at, Math.max(at, piece.from)) + piece.text;
    if (piece.cell === "open") cell = out.length;
    if (piece.cell === "close") out = out.slice(0, cell) + out.slice(cell).padEnd(piece.width!);
    at = Math.max(at, piece.to);
  }
  return out + state.sliceDoc(at);
}

const focused = attend.of({ focused: true });
/** The note with the caret in it, in place of the `¦`. */
function withCaret(marked: string, extra: Extension = []) {
  const at = marked.indexOf("¦");
  return createState(marked.replace("¦", ""), extra).update({ selection: { anchor: at }, effects: focused }).state;
}
/** The note with its caret on a last line of its own. */
const away = (text: string) => drawn(withCaret(`${text}\n\n¦`)).slice(0, -2);

describe("marks_are_hidden_until_their_line_is_edited", () => {
  const text = "A **bold** word\n~~gone~~ `code` *slant*\nand **more**\n";

  it("shows the marks of the caret's line only", () => {
    expect(drawn(withCaret("A **bold** word\n~~go¦ne~~ `code` *slant*\nand **more**\n"))).toBe(
      "A bold word\n~~gone~~ `code` *slant*\nand more\n",
    );
  });

  it("shows them at both ends of the line", () => {
    expect(drawn(withCaret("one\n¦**two**\n"))).toBe("one\n**two**\n");
    expect(drawn(withCaret("one\n**two**¦\n"))).toBe("one\n**two**\n");
  });

  it("shows every line a selection touches, and keeps the rest hidden", () => {
    const state = createState(text);
    const over = (anchor: number, head: number) => drawn(state.update({ selection: { anchor, head } }).state);
    expect(over(4, 20)).toBe("A **bold** word\n~~gone~~ `code` *slant*\nand more\n");
    expect(over(20, 4)).toBe("A **bold** word\n~~gone~~ `code` *slant*\nand more\n");
    // Up to the very start of the last line.
    expect(over(20, 40)).toBe("A bold word\n~~gone~~ `code` *slant*\nand **more**\n");
    expect(over(0, text.length)).toBe(text);
  });

  it("shows the lines of several selections", () => {
    const state = createState(text, EditorState.allowMultipleSelections.of(true));
    const two = EditorSelection.create([EditorSelection.range(0, 3), EditorSelection.range(42, 44)]);
    expect(drawn(state.update({ selection: two }).state)).toBe("A **bold** word\ngone code slant\nand **more**\n");
  });

  it("hides them all while the caret is not on screen, but not those of a selection", () => {
    const state = createState(text);
    expect(drawn(state)).toBe("A bold word\ngone code slant\nand more\n");
    const left = withCaret("A **bo¦ld** word\n").update({ effects: attend.of({ focused: false }) }).state;
    expect(drawn(left)).toBe("A bold word\n");
    expect(drawn(state.update({ selection: { anchor: 0, head: 3 } }).state)).toBe("A **bold** word\ngone code slant\nand more\n");
  });

  it("never changes the text", () => {
    const state = withCaret("---\ntags: [x]\n---\n# T\n- [x] **a** [[b|c]]\n¦");
    expect(drawn(state)).not.toBe(state.sliceDoc());
    expect(state.sliceDoc()).toBe("---\ntags: [x]\n---\n# T\n- [x] **a** [[b|c]]\n");
  });

  it("looks only at the lines asked for", () => {
    const state = createState("**one**\n**two**\n**three**\n");
    const at: number[] = [];
    marks(state, [{ from: 8, to: 15 }]).between(0, state.doc.length, (from) => void at.push(from));
    expect(Math.min(...at)).toBe(8);
    expect(Math.max(...at)).toBeLessThan(16);
  });
});

describe("what_stands_for_each_kind_of_source", () => {
  it.each([
    ["a heading", "# Title", "Title"],
    ["a closed heading", "## Part ##", "Part "],
    ["an underlined heading", "Title\n===", "Title\n"],
    ["a bullet", "- one\n* two\n+ three", "• one\n• two\n• three"],
    ["a nested bullet", "- one\n  - two", "• one\n  • two"],
    ["a number", "1. one\n12) two", "1. one\n12) two"],
    ["a mark too wide for the gutter", "123456789. one", "123456789. one"],
    ["an open and a done task", "- [ ] one\n- [x] two\n- [X] three", "☐ one\n☑ two\n☑ three"],
    ["a numbered task", "1. [ ] one", "1. ☐ one"],
    ["a quote", "> one\n> two", "one\ntwo"],
    ["a list in a quote", "> - one\n> 1. two\n> - [ ] three", "• one\n1. two\n☐ three"],
    ["a fence", "```js\n**a** [[b]]\n```", "js\n**a** [[b]]\n"],
    ["a rule", "one\n\n***", "one\n\n"],
    ["a link", '[site](https://example.com "Hint") on', "site on"],
    ["bold in a link", "[a **b**](https://example.com)", "a b"],
    ["a link by its label", "[site][s]\n\n[s]: https://example.com", "site\n\n[s]: https://example.com"],
    ["a link over two lines", "[one\ntwo](https://example.com)", "one\ntwo"],
    ["a link with no words", "[](https://example.com)", "[](https://example.com)"],
    ["a bare address", "<https://example.com> https://example.org", "https://example.com https://example.org"],
    ["a word in brackets", "[word] and [ ]", "[word] and [ ]"],
    ["an image", "![a cat](cat.png)", "🖼a cat"],
    ["an image with no words", "![](cat.png)", "![](cat.png)"],
    ["a note link", "[[Note]] and ![[Other]]", "Note and Other"],
    ["a note link with its own words", "[[Note#Part|the part]]", "the part"],
    ["a note link with no words", "[[Note|]]", "Note"],
    ["underscores in a note's name", "[[_draft_ a]]", "_draft_ a"],
    ["an escaped mark", "\\*not bold\\*", "*not bold*"],
  ])("%s", (_, source, seen) => expect(away(source)).toBe(seen));

  it("keeps the columns of a table in line", () => {
    const table = "| a        | b |\n|----------|---|\n| **bold** | 1 |\n| [[x\\|y]] | 2 |\n| [z](q.md) | 3 |";
    expect(away(table)).toBe("| a        | b |\n\n| bold     | 1 |\n| y        | 2 |\n| z        | 3 |");
  });
});

describe("columns_are_as_wide_as_their_widest_cell", () => {
  const table = "| Name | What | Price |\n|---|---|---|\n| a | [long words](https://example.com) | 1 |\n| **bold** x | | 20 |\n| b || 3 |";

  it("lines up a table that is not lined up in its source", () => {
    expect(away(table)).toBe(
      [
        "| Name   | What       | Price |",
        "",
        "| a      | long words | 1     |",
        "| bold x |            | 20    |",
        "| b      |            | 3     |",
      ].join("\n"),
    );
  });

  it("does so without bars at the ends, in a quote, and in rows with too few cells", () => {
    expect(away("a | b\n--|--\nlong | c")).toBe("a    | b\n\nlong | c");
    expect(away("> | a | b |\n> |--|--|\n> | long | c |")).toBe("| a    | b |\n\n| long | c |");
    expect(away("| a | b |\n|--|--|\n| longer |\n| c | d |")).toBe("| a      | b |\n\n| longer |\n| c      | d |");
  });

  it("does not take the bar in a note link for the end of a cell", () => {
    expect(away("| a | b |\n|--|--|\n| [[Note|words]] | c |")).toBe("| a     | b |\n\n| words | c |");
  });

  it("gives a wide character more room than a letter", () => {
    const styles: string[] = [];
    marks(createState("| 日本 | b |\n|--|--|\n| x | c |")).between(2, 3, (_from, _to, deco) => void styles.push(deco.spec.attributes?.style ?? ""));
    expect(styles.join()).toContain("--width: 7;");
  });

  it("shows the line of the caret as it was written, and moves no other", () => {
    const rows = drawn(withCaret(table.replace("**bold**", "**bo¦ld**"))).split("\n");
    expect(rows[3]).toBe("| **bold** x | | 20 |");
    expect(rows[2]).toBe("| a      | long words | 1     |");
    expect(drawn(withCaret(table.replace("|---|", "|-¦--|"))).split("\n")[1]).toBe("|---|---|---|");
  });

  it("counts the rows that are out of sight", () => {
    const state = createState(table);
    let width = "";
    marks(state, [{ from: 0, to: 5 }]).between(0, 5, (_from, _to, deco) => {
      if (deco.spec.class === "cm-cell") width = deco.spec.attributes.style;
    });
    // " bold x " is in the fourth line.
    expect(width).toContain("--width: 8;");
  });

  it("draws each table once for ranges that share it", () => {
    const count = (ranges?: { from: number; to: number }[]) => marks(createState(table), ranges).size;
    expect(count([{ from: 0, to: 5 }, { from: 60, to: 70 }])).toBe(count());
  });
});

describe("a_read_only_note_shows_no_marks_for_its_unseen_caret", () => {
  const shown = noteShelf().show("a.md", "**one**\n- [ ] two\n", undefined, 2, true)!.state.update({ effects: focused }).state;

  it("hides them at the caret and shows them in a selection", () => {
    expect(drawn(shown)).toBe("one\n☐ two\n");
    expect(drawn(shown.update({ selection: { anchor: 0, head: 3 } }).state)).toBe("**one**\n☐ two\n");
  });

  it("keeps its tasks as they are", () => expect(toggleTask(shown, 8)).toBeUndefined());
});

describe("front_matter_is_hidden_until_it_is_edited", () => {
  const text = "---\ntags: [x]\n---\nBody\n";

  it("is out of sight as a whole and comes back as a whole", () => {
    expect(drawn(withCaret("---\ntags: [x]\n---\n¦Body\n"))).toBe("\nBody\n");
    expect(drawn(withCaret("---\ntags: [¦x]\n---\nBody\n"))).toBe(text);
    expect(drawn(withCaret("---\ntags: [x]\n---¦\nBody\n"))).toBe(text);
  });

  it("comes back for a match found in it", () => {
    let state = createState(text, finder);
    state = state.update({ effects: setFind.of({ text: "tags", caseSensitive: false }) }).state;
    state = state.update(step(state, 1)!).state;
    expect(state.sliceDoc(state.selection.main.from, state.selection.main.to)).toBe("tags");
    expect(drawn(state)).toBe(text);
  });

  it("is not joined with the first line by a Backspace while out of sight", () => {
    let state = withCaret("---\ntags: [x]\n---\n¦Body\n");
    const backspace = () => {
      const view = { state, dispatch: (spec: object) => (state = "state" in spec ? (spec.state as EditorState) : state.update(spec).state) };
      const bindings = state.facet(keymap).flat().filter((binding) => binding.key === "Backspace");
      return bindings.some((binding) => binding.run?.(view as unknown as EditorView));
    };
    expect(backspace()).toBe(true);
    // Only shown at first; the next press is an ordinary one.
    expect(state.sliceDoc()).toBe(text);
    expect(drawn(state)).toBe(text);
    backspace();
    expect(state.sliceDoc()).toBe("---\ntags: [x]\n--\nBody\n");
  });
});

describe("lines_keep_still_under_a_pressed_mouse", () => {
  const press = attend.of({ pressed: true });
  const release = attend.of({ pressed: false });

  it("shows marks when the button comes up", () => {
    let state = withCaret("¦one\n**two**\n").update({ effects: press }).state;
    state = state.update({ selection: { anchor: 8 } }).state;
    expect(drawn(state)).toBe("one\ntwo\n");
    expect(drawn(state.update({ effects: release }).state)).toBe("one\n**two**\n");
  });

  it("shows them at once for an edit", () => {
    const state = withCaret("¦one\n**two**\n").update({ effects: press }).state;
    expect(drawn(state.update({ selection: { anchor: 6 }, changes: { from: 6, insert: "a" } }).state)).toBe("one\n**atwo**\n");
  });
});

describe("a_task_box_changes_one_character", () => {
  const press = (state: EditorState, at: number) => state.update(toggleTask(state, at)!).state;
  const text = "**a**\n- [ ] one\n> 1. [X] two\n";

  it("ticks and unticks, from anywhere on its line", () => {
    const state = createState(text);
    expect(press(state, 6).sliceDoc()).toBe("**a**\n- [x] one\n> 1. [X] two\n");
    expect(press(press(state, 6), 14).sliceDoc()).toBe(text);
    expect(press(state, 16).sliceDoc()).toBe("**a**\n- [ ] one\n> 1. [ ] two\n");
    const { changes } = state.update(toggleTask(state, 6)!);
    const changed: number[][] = [];
    changes.iterChanges((...at) => void changed.push(at.slice(0, 4) as number[]));
    expect(changed).toEqual([[9, 10, 9, 10]]);
  });

  it("is one step to undo, and leaves the caret alone", () => {
    let state = withCaret("**a¦**\n- [ ] one\n");
    state = state.update({ changes: { from: 3, insert: "b" }, selection: { anchor: 4 }, userEvent: "input.type" }).state;
    state = press(state, 8);
    expect(state.selection.main.head).toBe(4);
    undo({ state, dispatch: (tr: Transaction) => (state = tr.state) });
    expect(state.sliceDoc()).toBe("**ab**\n- [ ] one\n");
  });

  it("is only for tasks", () => {
    const state = createState("- one\n```\n- [ ] code\n```\n");
    expect(toggleTask(state, 0)).toBeUndefined();
    expect(toggleTask(state, 12)).toBeUndefined();
  });
});
