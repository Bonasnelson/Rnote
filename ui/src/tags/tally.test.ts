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

it("a_tag_without_a_colour_is_blue", () => {
  expect(colorOf({ work: "green" }, "Work")).toBe("green");
  expect(colorOf({ work: "green" }, "ideas")).toBe("blue");
  // Names that every object already answers to.
  expect(colorOf({}, "constructor")).toBe("blue");
  expect(colorOf({}, "__proto__")).toBe("blue");
});
