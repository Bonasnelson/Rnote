import { describe, expect, it } from "vitest";
import { marked } from "./marked";

const line = (text: string, start: number, end: number) => ({ line: 1, text, start, end });

describe("a matching line", () => {
  it("is cut at the match, without its indent", () => {
    expect(marked(line("  - buy milk today", 8, 12))).toEqual({ before: "- buy ", match: "milk", after: " today" });
  });

  it("keeps only the end of a long start, so a narrow column still shows the match", () => {
    const got = marked(line(`${"a".repeat(30)} then needle`, 36, 42));
    expect(got).toEqual({ before: `…${"a".repeat(18)} then `, match: "needle", after: "" });
  });

  it("never cuts a character in half", () => {
    // Each face is two UTF-16 units, which is what the positions count.
    expect(marked(line(`${"😀".repeat(30)}x`, 60, 61)).before).toBe(`…${"😀".repeat(24)}`);
  });
});
