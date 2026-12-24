import { expect, it } from "vitest";
import { pickChoices } from "./pick";

const known = ["Ideas", "work", "Work", "home/garden"];

it("pick_choices", () => {
  // Tags already on the note are left out, whatever the case; one name per tag.
  expect(pickChoices(known, ["IDEAS"], "")).toEqual({ tags: ["home/garden", "work"], match: null, create: null, error: null });
  // Typed text narrows without case, and an exact name is taken as written before.
  expect(pickChoices(known, [], "WOR")).toEqual({ tags: ["work"], match: null, create: "WOR", error: null });
  expect(pickChoices(known, [], " #Work ")).toEqual({ tags: ["work"], match: "work", create: null, error: null });
  // "Create" only for a new valid name.
  expect(pickChoices(known, [], "books")).toEqual({ tags: [], match: null, create: "books", error: null });
  expect(pickChoices(known, [], "two words")).toEqual({ tags: [], match: null, create: null, error: "A tag name cannot have spaces." });
  expect(pickChoices(known, ["ideas"], "Ideas")).toEqual({ tags: [], match: null, create: null, error: "This note already has that tag." });
});
