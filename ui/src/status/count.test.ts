import { expect, it } from "vitest";
import { countShown } from "./count";

it("the_note_on_screen_is_not_counted_twice", () => {
  expect(countShown("failed", 1)).toBe(0);
  // Other notes, or a count that does not include the note on screen, are still told.
  expect(countShown("failed", 2)).toBe(2);
  expect(countShown("saved", 1)).toBe(1);
  expect(countShown(undefined, 1)).toBe(1);
});
