import { describe, expect, it } from "vitest";
import { createState } from "../editor/state";
import { headings } from "./outline";

describe("the outline of a note", () => {
  it("lists headings with their rank and place, without their marks", () => {
    const state = createState("---\ntitle: x\n---\n# One\n\ntext\n\n## Two **bold** [[a|b]] ##\n\n```\n# not\n```\n\nThree\n===\n");
    expect(headings(state).map((one) => [one.rank, one.text])).toEqual([
      [1, "One"],
      [2, "Two bold b"],
      [1, "Three"],
    ]);
    expect(state.sliceDoc(headings(state)[0]!.from).startsWith("# One")).toBe(true);
  });

  it("is empty for a note with no heading", () => {
    expect(headings(createState("just text"))).toEqual([]);
  });
});
