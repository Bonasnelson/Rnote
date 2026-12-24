import { describe, expect, it } from "vitest";
import type { Graph } from "../../../contract/types/Graph";
import { draw, label, move, type Drawing } from "./graph";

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

  it("puts a second-step note beside the neighbour it hangs from, outward", () => {
    const drawing = draw(graph(["a", "b", "c"], [["x", "c"], ["y", "a"], ["z", "a"]]), true)!;
    expect(at(drawing)).toMatchObject({ x: [264, 0], y: [16, 0], z: [16, 1] });
    expect(drawing.lines.map(([from, to]) => `${from.name}-${to.name}`)).toEqual(["me-a", "me-b", "me-c", "c-x", "a-y", "a-z"]);
  });

  it("stops a column at 400 px", () => {
    const drawing = draw(graph(["a"], names(15, "x").map((name): [string, string] => [name, "a"])), true)!;
    // Rows 1 to 11 below the neighbour, then row 0 above it.
    expect(drawing.nodes.filter((node) => node.x === 16).map((node) => node.row)).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0]);
    expect([drawing.rows, drawing.more]).toEqual([12, 3]);
  });

  it("draws at most 30 notes", () => {
    const direct = names(10, "n");
    const drawing = draw(graph(direct, names(25, "x").map((name, i): [string, string] => [name, direct[i % 10]!])), true)!;
    expect([drawing.nodes.length, drawing.more]).toEqual([30, 6]);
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
