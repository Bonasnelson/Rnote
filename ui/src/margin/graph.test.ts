import { describe, expect, it } from "vitest";
import type { Graph } from "../../../contract/types/Graph";
import { draw, joined, label, move, renameNode, type Drawing } from "./graph";

/** A graph around "me": `direct` neighbours, and `outer` as [name, the neighbour it hangs from]. */
function graph(direct: string[], outer: [string, string][] = []): Graph {
  const node = (name: string, step: number) => ({ path: `${name}.md`, name, step, missing: false });
  return {
    nodes: [node("me", 0), ...direct.map((name) => node(name, 1)), ...outer.map(([name]) => node(name, 2))],
    edges: [
      ...direct.map((name) => ({ from: "me.md", to: `${name}.md` })),
      // Written the other way round: the direction of a link does not place anything.
      ...outer.map(([name, parent]) => ({ from: `${name}.md`, to: `${parent}.md` })),
    ],
  };
}
const at = (drawing: Drawing) => Object.fromEntries(drawing.nodes.map((node) => [node.name, [node.x, node.row]]));
const names = (count: number, stem: string) => Array.from({ length: count }, (_, i) => `${stem}${String(i).padStart(2, "0")}`);

describe("the drawing", () => {
  it("is not made for a note with no neighbours", () => {
    expect(draw(graph([]), false)).toBeUndefined();
  });

  it("fills the left column, then the right, around a row of its own for the current note", () => {
    const drawing = draw(graph(["a", "b", "c"]), false)!;
    expect(at(drawing)).toEqual({ me: [140, 1], a: [72, 0], b: [72, 2], c: [208, 0] });
    expect([drawing.rows, drawing.more]).toEqual([3, 0]);
    expect(drawing.lines.map(([from, to]) => `${from.name}-${to.name}`)).toEqual(["me-a", "me-b", "me-c"]);
  });

  it("draws the first 10 neighbours and counts the rest", () => {
    const drawing = draw(graph(names(22, "n")), false)!;
    expect(drawing.nodes.map((node) => node.name)).toEqual(["me", ...names(10, "n")]);
    expect([drawing.rows, drawing.more]).toEqual([6, 12]);
  });

  it("leaves second-step notes out until asked", () => {
    const drawing = draw(graph(["a"], [["x", "a"]]), false)!;
    expect(drawing.nodes.map((node) => node.name)).toEqual(["me", "a"]);
    expect(drawing.more).toBe(0);
  });

  it("puts second-step notes outward, each in a row of its own below the neighbour it hangs from", () => {
    const drawing = draw(graph(["a", "b", "c"], [["x", "c"], ["y", "a"], ["z", "a"]]), true)!;
    // The shorter right side is in the middle; no note is in the row of the current one.
    expect(at(drawing)).toEqual({ me: [140, 2], a: [72, 0], y: [16, 1], z: [16, 3], b: [72, 4], c: [208, 1], x: [264, 3] });
    expect(drawing.lines.map(([from, to]) => `${from.name}-${to.name}`)).toEqual(["me-a", "me-b", "me-c", "a-y", "a-z", "c-x"]);
  });

  it("stops a column at 400 px", () => {
    const drawing = draw(graph(["a"], names(15, "x").map((name): [string, string] => [name, "a"])), true)!;
    // One row is the neighbour's and one the current note's.
    expect(drawing.nodes.filter((node) => node.x === 16).map((node) => node.row)).toEqual([1, 2, 3, 4, 6, 7, 8, 9, 10, 11]);
    expect([drawing.rows, drawing.more]).toEqual([12, 5]);
  });

  it("has a place of its own for every note, so every label can be read", () => {
    const direct = names(10, "n");
    const drawing = draw(graph(direct, names(25, "x").map((name, i): [string, string] => [name, direct[i % 10]!])), true)!;
    const places = drawing.nodes.map((node) => `${node.x < 140 ? "left" : node.x > 140 ? "right" : "middle"} ${node.row}`);
    expect(new Set(places).size).toBe(places.length);
    expect(drawing.nodes.filter((node) => node.row === drawing.nodes[0]!.row)).toHaveLength(1);
    expect([drawing.nodes.length, drawing.rows, drawing.more]).toEqual([23, 12, 13]);
  });

  it("knows the notes a note is drawn joined to", () => {
    const drawing = draw(graph(["a", "b"], [["x", "a"]]), true)!;
    expect([...joined(drawing, "a.md")].sort()).toEqual(["a.md", "me.md", "x.md"]);
    expect([...joined(drawing, "x.md")].sort()).toEqual(["a.md", "x.md"]);
  });
});

it("moves between dots with the arrows, and stays put at an edge", () => {
  const { nodes } = draw(graph(["a", "b", "c"]), false)!;
  const from = (name: string, key: string) => move(nodes, nodes.find((node) => node.name === name)!, key).name;
  expect([from("me", "ArrowLeft"), from("me", "ArrowRight")]).toEqual(["a", "c"]);
  expect([from("a", "ArrowDown"), from("b", "ArrowUp"), from("a", "ArrowRight"), from("c", "ArrowLeft")]).toEqual(["b", "a", "me", "me"]);
  expect([from("a", "ArrowUp"), from("a", "ArrowLeft"), from("me", "ArrowDown")]).toEqual(["a", "a", "me"]);
});

it("cuts a label at 18 characters, and says when the note is missing", () => {
  const node = { path: "", step: 1, missing: false };
  expect(label({ ...node, name: "Eighteen letters!!" })).toBe("Eighteen letters!!");
  expect(label({ ...node, name: "Nineteen characters" })).toBe("Nineteen characte…");
  expect(label({ ...node, name: "Plan", missing: true })).toBe("Plan (missing)");
  expect(label({ ...node, name: "Quarterly plan", missing: true })).toBe("Quarter… (missing)");
});

it("a_renamed_note_keeps_its_place_and_lines", () => {
  const before = graph(["a"], [["c", "a"]]);
  const after = renameNode(before, "a.md", "Sub/z.md");
  expect(after.nodes.map(({ path, name, step }) => [path, name, step])).toEqual([["me.md", "me", 0], ["Sub/z.md", "z", 1], ["c.md", "c", 2]]);
  expect(after.edges).toEqual([{ from: "me.md", to: "Sub/z.md" }, { from: "c.md", to: "Sub/z.md" }]);
});
