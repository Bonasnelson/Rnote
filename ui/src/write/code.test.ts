import { ensureSyntaxTree, foldable } from "@codemirror/language";
import { languages } from "@codemirror/language-data";
import { EditorState } from "@codemirror/state";
import { classHighlighter, highlightTree } from "@lezer/highlight";
import { describe, expect, it } from "vitest";
import { createState } from "../editor/state";
import { codeSupport, colour } from "./code";

const note = "# One\n\ntext\n\n## Two\n\n```js\nfunction add(a) {\n  return a;\n}\n```\n\n# Three\n";

async function state() {
  await languages.find((one) => one.name === "JavaScript")!.load();
  const made: EditorState = createState(note, codeSupport);
  // Parsed to the end, however busy the machine is.
  ensureSyntaxTree(made, made.doc.length, 5000);
  // The state sees what was parsed only after another transaction.
  return made.update({}).state;
}
const folded = (from: EditorState, line: number) => {
  const { from: start, to } = from.doc.line(line);
  const range = foldable(from, start, to);
  return range && from.sliceDoc(range.from, range.to);
};

describe("code in a note", () => {
  it("is read by its own language", async () => {
    const found: string[] = [];
    const made = await state();
    highlightTree(ensureSyntaxTree(made, made.doc.length, 5000)!, classHighlighter, (from, to, classes) => {
      if (classes === "tok-keyword") found.push(made.sliceDoc(from, to));
    });
    expect(found).toEqual(["function", "return"]);
  });

  it("folds a heading section up to the next of its rank, and a function", async () => {
    const made = await state();
    expect(folded(made, 1)).toContain("## Two");
    expect(folded(made, 1)).not.toContain("# Three");
    expect(folded(made, 8)).toBe("\n  return a;\n");
  });

  it("colours a drawn block, and leaves an unknown language as it is", async () => {
    expect(await colour("const a = 1;", "js")).toContainEqual({ text: "const", classes: "tok-keyword" });
    expect(await colour("x", "nosuchlanguage")).toBeUndefined();
    const parts = await colour("a = 1\nb = 2", "py");
    expect(parts!.map((part) => part.text).join("")).toBe("a = 1\nb = 2");
  });
});
