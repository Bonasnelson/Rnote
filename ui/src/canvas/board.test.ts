import { expect, it } from "vitest";
import * as board from "./board";

/** As another app might have written it, with fields this one does not know. */
const theirs = JSON.stringify({
  version: "9",
  nodes: [
    { id: "a", type: "text", x: 0, y: 0, width: 200, height: 100, text: "Hello", styleAttributes: { shape: "pill" } },
    { id: "b", type: "file", x: 400, y: 0, width: 200, height: 100, file: "Projects/Ideas.md" },
    { id: "c", type: "shape", note: "from a plugin" },
  ],
  edges: [{ id: "e", fromNode: "a", toNode: "b", label: "leads to", weight: 3 }],
});

const open = () => board.parse(theirs)!;

it("keeps_every_field_it_does_not_know", () => {
  const moved = board.patch(open(), "a", { x: 40, y: 24 });
  const written = JSON.parse(board.write(moved));
  const expected = JSON.parse(theirs);
  Object.assign(expected.nodes[0], { x: 40, y: 24 });
  expect(written).toEqual(expected);
});

it("reads_only_an_object_with_lists", () => {
  for (const text of ["", "{", "[]", "3", "null", '{"nodes":{}}', '{"edges":"x"}']) expect(board.parse(text)).toBeNull();
  expect(board.parse("{}")).toEqual({ nodes: [], edges: [] });
});

it("shows_only_what_it_can_place", () => {
  const odd = board.parse('{"nodes":[null,7,{"id":"a","type":"text","x":"1","y":0,"width":1,"height":1}],"edges":[{"id":"e"}]}')!;
  expect(board.cards(odd)).toEqual([]);
  expect(board.lines(odd)).toEqual([]);
  expect(board.cards(open()).map((card) => card.id)).toEqual(["a", "b"]);
  expect(board.lines(open()).map((line) => line.id)).toEqual(["e"]);
});

it("takes_a_cards_lines_with_it", () => {
  const left = board.remove(open(), "b");
  expect(board.cards(left).map((card) => card.id)).toEqual(["a"]);
  expect(left.edges).toEqual([]);
  const unlinked = board.remove(open(), "e");
  expect(unlinked.edges).toEqual([]);
  expect(board.cards(unlinked)).toHaveLength(2);
});

it("connects_two_cards_once_and_never_one_to_itself", () => {
  const start = open();
  expect(board.connect(start, "a", "a")).toBe(start);
  expect(board.connect(start, "a", "b")).toBe(start);
  expect(board.connect(start, "a", "gone")).toBe(start);
  const back = board.connect(start, "b", "a", "bottom");
  expect(back.edges).toHaveLength(2);
  expect(back.edges[1]).toMatchObject({ fromNode: "b", toNode: "a", fromSide: "bottom", toSide: "right" });
});

it("adds_cards_where_none_already_sits", () => {
  const one = board.add(board.parse("{}")!, { type: "text", text: "" }, { x: 100, y: 80 });
  const two = board.add(one.board, { type: "file", file: "a.md" }, { x: 100, y: 80 });
  expect(one.board.nodes[0]).toMatchObject({ type: "text", x: 100, y: 80, width: 260, height: 140 });
  expect(two.board.nodes[1]).toMatchObject({ type: "file", file: "a.md", x: 124, y: 104 });
  expect(two.id).not.toBe(one.id);
  expect(two.id).toMatch(/^[0-9a-f]{16}$/);
});

it("draws_a_line_between_the_facing_sides", () => {
  const [a, b] = board.cards(open());
  // Right of a (200, 50) to left of b (400, 50).
  expect(board.path(a, b, {})).toBe("M 200 50 C 300 50, 300 50, 400 50");
});

it("measures_what_is_on_the_board", () => {
  expect(board.bounds(board.cards(open()))).toEqual({ x: 0, y: 0, width: 600, height: 100 });
  expect(board.bounds([])).toEqual({ x: 0, y: 0, width: 0, height: 0 });
});

it("takes_only_listed_colours_and_hex", () => {
  expect(board.colour("1")).toBe("var(--tag-red)");
  expect(board.colour("#A0b1C2")).toBe("#A0b1C2");
  for (const odd of [undefined, "7", "red", "url(x)", "#12", "#1234567"]) expect(board.colour(odd)).toBeUndefined();
});
