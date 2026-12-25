import { markdown } from "@codemirror/lang-markdown";
import { EditorState } from "@codemirror/state";
import { describe, expect, test } from "vitest";
import { formulaAt } from "./math";

/** `^` is the caret. */
function at(marked: string) {
  const pos = marked.indexOf("^");
  const state = EditorState.create({ doc: marked.replace("^", ""), extensions: [markdown()] });
  return formulaAt(state, pos)?.source ?? null;
}

describe("formulaAt", () => {
  test("the formula the caret is in, in a line or on its own lines", () => {
    expect(at("Area is $\\pi r^^2$ today")).toBe("\\pi r^2");
    expect(at("Area is $a+^b$ and $c$")).toBe("a+b");
    expect(at("Sum\n\n$$\nx + ^y\n$$\n\nmore")).toBe("\nx + y\n");
    expect(at("$a$ then ^text $b$")).toBeNull();
  });

  test("money, code and escaped dollars are not formulas", () => {
    expect(at("It costs $5 and^ $10 now")).toBeNull();
    expect(at("Run `echo $H^OME$` here")).toBeNull();
    expect(at("```\n$a^b$\n```")).toBeNull();
    expect(at("\\$a^b\\$")).toBeNull();
  });

  test("a formula does not cross an empty line", () => {
    expect(at("$$\na^\n\nb\n$$")).toBeNull();
  });
});
