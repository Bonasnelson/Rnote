import { describe, expect, test } from "vitest";
import { matches } from "./enhance";

describe("matches", () => {
  const rows = ["Tea 3 green", "Coffee 4 black", "Cocoa 5 brown"];

  test("rows that hold every word, in any order and any case", () => {
    expect(matches(rows, "BLACK cof")).toEqual([false, true, false]);
    expect(matches(rows, "co")).toEqual([false, true, true]);
    expect(matches(rows, "tea black")).toEqual([false, false, false]);
  });

  test("nothing asked for shows every row", () => {
    expect(matches(rows, "   ")).toEqual([true, true, true]);
  });
});
