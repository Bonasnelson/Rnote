import { describe, expect, test } from "vitest";
import { choices, summary } from "./compare";

describe("choices", () => {
  test("earlier versions of this note first, newest first, then the other notes", () => {
    const found = choices("work/a.md", ["b.md", "work/a.md", "work/c.md"], [
      { id: "old", keptAt: Date.UTC(2026, 0, 2, 12) },
      { id: "new", keptAt: Date.UTC(2026, 5, 2, 12) },
    ]);
    expect(found.map((one) => one.kind + " " + one.key)).toEqual(["version new", "version old", "note b.md", "note work/c.md"]);
    expect(found[0]!.label).toContain("2026");
    expect(found[2]!.label).toBe("b");
    expect(found[3]!.label).toBe("work/c");
  });
});

describe("summary", () => {
  const before = "one\ntwo\nthree\nfour\nfive\n";

  test("counts the places that differ", () => {
    expect(summary(before, before)).toBe("The two are the same.");
    expect(summary(before, "one\ntwo!\nthree\nfour\nfive\n")).toBe("1 place differs.");
    // A line added near the top and a line removed near the end.
    expect(summary(before, "zero\none\ntwo\nthree\nfive\n")).toBe("2 places differ.");
  });
});
