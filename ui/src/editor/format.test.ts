import { undo } from "@codemirror/commands";
import { EditorState, type Transaction } from "@codemirror/state";
import { keymap, type EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { format, type Format } from "./format";
import { createState } from "./state";

// "‸" is the caret; "«" and "»" are the ends of a selection.
function load(input: string, locked = false) {
  const caret = input.indexOf("‸");
  const from = caret < 0 ? input.indexOf("«") : caret;
  const to = caret < 0 ? input.indexOf("»") - 1 : caret;
  const state = createState(input.replace(/[‸«»]/g, ""), EditorState.readOnly.of(locked));
  return state.update({ selection: { anchor: from, head: to } }).state;
}

function show(state: EditorState) {
  const { from, to } = state.selection.main;
  const text = state.doc.toString();
  if (from === to) return `${text.slice(0, from)}‸${text.slice(from)}`;
  return `${text.slice(0, from)}«${text.slice(from, to)}»${text.slice(to)}`;
}

/** The text after the command, or "unchanged" if it does nothing. */
function run(input: string, what: Format, locked = false) {
  const state = load(input, locked);
  const spec = format(state, what);
  return spec ? show(state.update(spec).state) : "unchanged";
}

it("inline_marks_toggle", () => {
  expect(run("a «word» b", "bold")).toBe("a **«word»** b");
  expect(run("a **«word»** b", "bold")).toBe("a «word» b");
  expect(run("a «**word**» b", "bold")).toBe("a «word» b");
  expect(run("a __wo‸rd__ b", "bold")).toBe("a wo‸rd b");
  expect(run("a wo‸rd b", "italic")).toBe("a *wo‸rd* b");
  expect(run("a word‸ b", "strike")).toBe("a ~~word‸~~ b");
  expect(run("**«word»**", "italic")).toBe("***«word»***");
  expect(run("***«word»***", "italic")).toBe("**«word»**");
  expect(run("a ‸ b", "bold")).toBe("a **‸** b");
  expect(run("a **‸** b", "bold")).toBe("a ‸ b");
  expect(run("a **‸** b", "italic")).toBe("a ***‸*** b");
  expect(run("- «one\n- [ ] two\n\n## three»", "bold")).toBe("- **«one**\n- [ ] **two**\n\n## **three»**");
});

it("inline_marks_go_around_links", () => {
  expect(run("a [[Fie‸ld notes]] b", "bold")).toBe("a **[[Fie‸ld notes]]** b");
  expect(run("a «b [[No»te]] c", "bold")).toBe("a **«b [[Note]]»** c");
  expect(run("[a](https://x.y/pa«ge»)", "italic")).toBe("*«[a](https://x.y/page)»*");
  expect(run("go https://exa«mple».com now", "strike")).toBe("go ~~«https://example.com»~~ now");
  expect(run("[wo«rd»](https://x.y)", "bold")).toBe("[wo**«rd»**](https://x.y)");
});

it("inline_marks_leave_block_lines_whole", () => {
  expect(run("«| a | b |\n|---|---|\n| c | d |»", "bold")).toBe("unchanged");
  expect(run("«one\n\n***\n\ntwo»", "bold")).toBe("**«one**\n\n***\n\n**two»**");
  expect(run("«Title\n===»", "bold")).toBe("**«Title»**\n===");
  expect(run("| a‸b | c |\n|---|---|", "bold")).toBe("| **a‸b** | c |\n|---|---|");
});

it("inline_marks_stay_clean", () => {
  expect(run("«word » next", "bold")).toBe("**«word»**  next");
  expect(run("«aa **b»b** cc", "bold")).toBe("**«aa bb»** cc");
  expect(run("«**a** and **b**»", "bold")).toBe("**«a and b»**");
  expect(run("a `co‸de` b", "bold")).toBe("unchanged");
  expect(run("«x `co»de` y", "bold")).toBe("**«x `code`»** y");
});

it("locked_text_is_not_touched", () => {
  for (const what of ["bold", "h1", "link", "table", "clear"] as const) {
    expect(run("---\ntitle: «A»\n---\ntext", what), what).toBe("unchanged");
    expect(run("```\n«code»\n```", what), what).toBe("unchanged");
    expect(run("a «word» b", what, true), what).toBe("unchanged");
  }
});

it("line_marks_replace_and_toggle", () => {
  expect(run("Ti‸tle", "h1")).toBe("# Ti‸tle");
  expect(run("# Ti‸tle", "h3")).toBe("### Ti‸tle");
  expect(run("### Ti‸tle", "h3")).toBe("Ti‸tle");
  expect(run("‸", "bullets")).toBe("- ‸");
  expect(run("«one\n\ntwo»", "bullets")).toBe("- «one\n\n- two»");
  expect(run("- «one\n- two»", "bullets")).toBe("«one\ntwo»");
  expect(run("«- one\n## two»", "tasks")).toBe("- [ ] «one\n- [ ] two»");
  expect(run("«- [x] done\nnew»", "tasks")).toBe("- [x] «done\n- [ ] new»");
  expect(run("> qu‸ote", "bullets")).toBe("> - qu‸ote");
  expect(run("«a\n  b\n  c\nd»", "numbers")).toBe("1. «a\n  1. b\n  2. c\n2. d»");
});

it("line_marks_skip_what_would_break", () => {
  expect(run("| a | b |\n|---|---|\n| c‸ |  |", "h1")).toBe("unchanged");
  expect(run("text\n\n**‸*", "bullets")).toBe("unchanged");
  expect(run("Ti‸tle\n===\nbody", "h2")).toBe("## Ti‸tle\nbody");
  expect(run("Ti‸tle\n---\nbody", "h2")).toBe("Ti‸tle\nbody");
  expect(run("«one\n»two", "h1")).toBe("# «one»\ntwo");
});

it("link_wraps_and_unwraps", () => {
  expect(run("see «this» now", "link")).toBe("see [this](«url») now");
  expect(run("see th‸is now", "link")).toBe("see [this](«url») now");
  expect(run("‸", "link")).toBe("[text](«url»)");
  expect(run("go «https://example.com» now", "link")).toBe("go [«text»](https://example.com) now");
  expect(run("go [th‸is](https://example.com) now", "link")).toBe("go «this» now");
  expect(run("a [[No‸te]] b", "link")).toBe("unchanged");
  expect(run("«one\ntwo»", "link")).toBe("unchanged");
});

it("table_goes_on_its_own_lines", () => {
  const table = "| ‸    |     |\n| --- | --- |\n|     |     |";
  expect(run("‸", "table")).toBe(table);
  expect(run("one‸\ntwo", "table")).toBe(`one\n\n${table}\n\ntwo`);
  expect(run("one\n‸", "table")).toBe(`one\n\n${table}`);
  expect(run("| a‸ | b |\n|---|---|\n\nend", "table")).toBe(`| a | b |\n|---|---|\n\n${table}\n\nend`);
});

it("link_and_table_keep_blocks_whole", () => {
  expect(run("«- item»", "link")).toBe("- [item](«url»)");
  const table = "| ‸    |     |\n| --- | --- |\n|     |     |";
  expect(run("Ti‸tle\n===", "table")).toBe(`Title\n===\n\n${table}`);
  expect(run("> a‸\n> b", "table")).toBe(`> a\n> b\n\n${table}`);
});

it("clear_keeps_the_words", () => {
  expect(run("## **Bo‸ld** and *it* ~~no~~ [site](https://x.y)", "clear")).toBe("Bo‸ld and it no site");
  expect(run("> - [ ] ta‸sk", "clear")).toBe("ta‸sk");
  expect(run("Ti‸tle\n===", "clear")).toBe("Ti‸tle");
  expect(run("![a](b.png) [[Note]] `**c**`‸", "clear")).toBe("unchanged");
  expect(run("  pla‸in", "clear")).toBe("unchanged");
});

describe("in the editor", () => {
  const press = (state: EditorState, key: string, composing = false) => {
    let current = state;
    const view = {
      get state() {
        return current;
      },
      composing,
      dispatch: (spec: Parameters<EditorState["update"]>[0] | Transaction) => {
        current = "state" in (spec as object) ? (spec as Transaction).state : current.update(spec as object).state;
      },
    } as unknown as EditorView;
    const binding = state.facet(keymap).flat().find((b) => b.key === key)!;
    const handled = binding.run!(view);
    return { handled, state: () => current, view };
  };

  it("shortcuts_win_over_defaults", () => {
    const wants = { "Mod-b": "**«word»**", "Mod-i": "*«word»*", "Mod-k": "[word](«url»)" };
    for (const [key, want] of Object.entries(wants)) expect(show(press(load("«word»"), key).state()), key).toBe(want);
    expect(show(press(load("«word»"), "Mod-b", true).state())).toBe("«word»");
    // Nothing to do is still handled, so no other command takes the key.
    expect(press(load("`co‸de`"), "Mod-i").handled).toBe(true);
  });

  it("one_undo_takes_a_press_back", () => {
    const { state, view } = press(load("a «word» b"), "Mod-b");
    undo(view);
    expect(state().doc.toString()).toBe("a word b");
  });
});
