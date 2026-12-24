import { expect, it } from "vitest";
import { draftTab } from "../drafts/drafts";
import { close, cycle, identities, labels, move, none, open, place, theirs } from "./tabs";

const three = ["a.md", "b.md", "c.md"].reduce(open, none);

it("open_twice_switches", () => {
  const again = open(three, "a.md");
  expect(again).toEqual({ paths: ["a.md", "b.md", "c.md"], active: "a.md" });
});

it("closing_moves_to_the_neighbour_and_tabs_reorder", () => {
  expect(close(open(three, "b.md"), "b.md")).toEqual({ paths: ["a.md", "c.md"], active: "c.md" });
  expect(close(three, "c.md").active).toBe("b.md");
  expect(close(three, "a.md").active).toBe("c.md");
  expect(close(open(none, "a.md"), "a.md")).toEqual(none);
  expect(cycle(three, 1).active).toBe("a.md");
  expect(cycle(three, -1).active).toBe("b.md");
  expect(cycle(none, 1)).toBe(none);
  expect(move(three, "a.md", 1).paths).toEqual(["b.md", "a.md", "c.md"]);
  expect(move(three, "a.md", -1)).toBe(three);
});

it("a_dragged_tab_takes_the_place_it_is_over", () => {
  expect(place(three, "a.md", "c.md").paths).toEqual(["b.md", "c.md", "a.md"]);
  expect(place(three, "c.md", "a.md").paths).toEqual(["c.md", "a.md", "b.md"]);
  expect(place(three, "a.md", "a.md")).toBe(three);
  expect(place(three, "gone.md", "a.md")).toBe(three);
});

it("same_names_show_folder", () => {
  expect(labels(["Ideas.md", "Projects/ideas.md", "Projects/Plan.md"])).toEqual([
    { path: "Ideas.md", name: "Ideas", folder: "Notes folder" },
    { path: "Projects/ideas.md", name: "ideas", folder: "Projects" },
    { path: "Projects/Plan.md", name: "Plan", folder: "" },
  ]);
});

it("their_version_has_its_own_tab_name", () => {
  expect(labels(["a.md", theirs("a.md")]).map((tab) => tab.name)).toEqual(["a", "a (theirs)"]);
});

it("draft_tabs_are_named_untitled", () => {
  const tabs = labels([draftTab(1), draftTab(2), "Untitled.md"]);
  // A draft is in no folder, even beside a note of the same name.
  expect(tabs.map((tab) => [tab.name, tab.folder])).toEqual([["Untitled", ""], ["Untitled 2", ""], ["Untitled", "Notes folder"]]);
});

it("a_note_keeps_its_identity_under_a_new_path", () => {
  const ids = identities();
  const [a, b] = [ids.of("a.md"), ids.of("b.md")];
  expect(a).not.toBe(b);
  ids.moved("a.md", "c.md");
  expect(ids.of("c.md")).toBe(a);
  // Another note under the old name is another note.
  expect([a, b]).not.toContain(ids.of("a.md"));
  // A name taken over is that of the note that took it.
  ids.moved("c.md", "b.md");
  expect(ids.of("b.md")).toBe(a);
});
