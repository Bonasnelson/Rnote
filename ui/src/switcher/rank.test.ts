import { describe, expect, it } from "vitest";
import { rank } from "./rank";

const paths = ["Projects/Ideas.md", "Journal/Meeting.md", "Old meeting notes.md", "Meetings.md", "Projects/RNotes.md", "Café.md"];
const found = (query: string) => rank(paths, query).map((note) => note.path);

describe("ranking notes for the switcher", () => {
  it("puts a name that starts with the query first, then a later word, then the folder", () => {
    expect(found("meet")).toEqual(["Journal/Meeting.md", "Meetings.md", "Old meeting notes.md"]);
    expect(found("notes")).toEqual(["Old meeting notes.md", "Projects/RNotes.md"]);
    expect(found("proj")).toEqual(["Projects/Ideas.md", "Projects/RNotes.md"]);
  });

  it("takes every word, in any order, ignoring case and accents", () => {
    expect(found("NOTES meeting")).toEqual(["Old meeting notes.md"]);
    expect(found("cafe")).toEqual(["Café.md"]);
    expect(found("  ")).toHaveLength(6);
  });

  it("does not match on the file extension", () => {
    expect(found(".md")).toEqual([]);
  });

  it("gives the name and the folder to show, by name when nothing is typed", () => {
    expect(rank(["b.md", "x/y/A.md"], "")).toEqual([
      { path: "x/y/A.md", name: "A", folder: "x/y" },
      { path: "b.md", name: "b", folder: "" },
    ]);
  });
});
