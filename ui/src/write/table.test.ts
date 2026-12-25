import { describe, expect, it } from "vitest";
import { createState } from "../editor/state";
import { fromCsv, sorted } from "./table";

/** The note after sorting by the column the caret `|>` stands in. */
function sort(marked: string, descending = false) {
  const at = marked.indexOf("^");
  const state = createState(marked.replace("^", ""));
  const spec = sorted(state.update({ selection: { anchor: at } }).state, descending);
  return spec ? state.update(spec).state.doc.toString() : null;
}

const table = "| Item | Price |\n| --- | --- |\n| pen | 10 |\n| cup | 9.5 |\n| hat |  |\n| bag | -1 |\n";

describe("sorting a table", () => {
  it("orders the rows by the caret's column, numbers as numbers, empty cells last", () => {
    expect(sort(table.replace("Price", "Pr^ice"))).toBe("| Item | Price |\n| --- | --- |\n| bag | -1 |\n| cup | 9.5 |\n| pen | 10 |\n| hat |  |\n");
    expect(sort(table.replace("Price", "Pr^ice"), true)).toBe("| Item | Price |\n| --- | --- |\n| pen | 10 |\n| cup | 9.5 |\n| bag | -1 |\n| hat |  |\n");
    expect(sort(table.replace("Item", "^Item"))).toBe("| Item | Price |\n| --- | --- |\n| bag | -1 |\n| cup | 9.5 |\n| hat |  |\n| pen | 10 |\n");
  });

  it("keeps a row of totals at the bottom and an escaped bar inside its cell", () => {
    expect(sort("a | ^n\n--|--\nx\\|y | 2\nz | 1\ntotal | =sum(n)\n")).toBe("a | n\n--|--\nz | 1\nx\\|y | 2\ntotal | =sum(n)\n");
  });

  it("does nothing outside a table or when the order is right", () => {
    expect(sort("te^xt")).toBeNull();
    expect(sort("| ^a |\n| - |\n| 1 |\n| 2 |\n")).toBeNull();
  });
});

describe("a table from CSV", () => {
  it("reads quoted commas, quotes and line breaks, and pads short rows", () => {
    expect(fromCsv('name,note\r\n"a, b","say ""hi""\nagain"\r\nc\r\n')).toEqual({
      table: '| name | note |\n| --- | --- |\n| a, b | say "hi" again |\n| c |  |',
    });
  });

  it("keeps bars and backslashes as text, and takes tabs or semicolons", () => {
    expect(fromCsv("a\tb\n1|2\tc\\|d\n")).toEqual({ table: "| a | b |\n| --- | --- |\n| 1\\|2 | c\\\\\\|d |" });
    expect(fromCsv("a;b\n1,5;2")).toEqual({ table: "| a | b |\n| --- | --- |\n| 1,5 | 2 |" });
  });

  it("refuses what is empty or too big", () => {
    expect(fromCsv("\n\n")).toEqual({ problem: "The file has no rows." });
    expect(fromCsv("a\n".repeat(2002))).toEqual({ problem: "Only up to 2,000 rows and 50 columns can be imported." });
    expect(fromCsv(`${"a,".repeat(50)}a`)).toEqual({ problem: "Only up to 2,000 rows and 50 columns can be imported." });
    expect(fromCsv("x".repeat(200_001))).toEqual({ problem: "The file is larger than 200 KB." });
  });
});
