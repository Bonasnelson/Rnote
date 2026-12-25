import { describe, expect, it } from "vitest";
import { nameProblem } from "./saved";

describe("the name of a saved search", () => {
  const saved = [{ name: "Open bills", query: "bill" }];

  it("is needed, and is used once whatever the case", () => {
    expect(nameProblem(saved, "  ")).toBe("Type a name.");
    expect(nameProblem(saved, " open BILLS ")).toBe("A saved search already has this name.");
  });

  it("is free otherwise", () => expect(nameProblem(saved, "Bills 2027")).toBeNull());
});
