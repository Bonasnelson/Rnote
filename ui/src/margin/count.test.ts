import { expect, it } from "vitest";
import { notChecked } from "./count";

it("counts the notes that were not checked", () => {
  expect(notChecked(0)).toBe("");
  expect(notChecked(1)).toBe("1 note is online-only and was not checked.");
  expect(notChecked(2)).toBe("2 notes are online-only and were not checked.");
});
