import { expect, it } from "vitest";
import { cards } from "../files/cards";
import { colorOf, stillThere, tally, tagged } from "./tally";

const notes = [
  { path: "a.md", tags: ["Work", "ideas"] },
  { path: "Journal/b.md", tags: ["work"] },
];

it("tally_merges_case", () => {
  expect(tally(notes)).toEqual([
    { key: "ideas", name: "ideas", count: 1 },
    { key: "work", name: "Work", count: 2 },
  ]);
  expect(tally([])).toEqual([]);
});

it("a_chosen_tag_with_no_note_left_falls_back_to_all_notes", () => {
  expect(stillThere("work", tally(notes))).toBe("work");
  expect(stillThere("gone", tally(notes))).toBe("");
});

it("a_tag_shows_its_notes_from_every_folder", () => {
  const entries = ["a.md", "Journal/b.md", "c.md"].map((path) => ({ path, kind: "note" as const, size: 0, modified: 0 }));
  const only = new Set(tagged(notes, "work"));
  expect(cards(entries, "", only).map((card) => card.path).sort()).toEqual(["Journal/b.md", "a.md"]);
});

it("a_tag_without_a_colour_gets_one_from_its_name", () => {
  // The code of "a" is 97, one more than a multiple of six.
  expect(["a", "b", "c", "d", "e", "f"].map((name) => colorOf({}, name))).toEqual(["green", "orange", "red", "pink", "purple", "blue"]);
  expect(colorOf({}, "Ideas")).toBe(colorOf({}, "ideas"));
  // Long enough to pass the largest whole number.
  expect(colorOf({}, "a".repeat(400))).toMatch(/^(blue|green|orange|red|pink|purple)$/);
});

it("a_chosen_tag_colour_wins", () => {
  expect(colorOf({ a: "red" }, "A")).toBe("red");
  // Names that every object already answers to.
  expect(colorOf({}, "constructor")).toMatch(/^(blue|green|orange|red|pink|purple)$/);
  expect(colorOf({}, "__proto__")).toMatch(/^(blue|green|orange|red|pink|purple)$/);
});
