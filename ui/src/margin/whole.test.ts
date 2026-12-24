import { describe, expect, it } from "vitest";
import type { Graph } from "../../../contract/types/Graph";
import { spread, toward } from "./whole";

const graph = (names: string[], links: [string, string][] = []): Graph => ({
  nodes: names.map((name) => ({ path: name, name, step: 0, missing: false })),
  edges: links.map(([from, to]) => ({ from, to })),
});
const apart = (a: { x: number; y: number }, b: { x: number; y: number }) => Math.hypot(a.x - b.x, a.y - b.y);
const many = (count: number) => Array.from({ length: count }, (_, i) => `n${String(i).padStart(3, "0")}`);

describe("spread", () => {
  it("places every note once, inside the drawing and clear of the others", () => {
    const { nodes, width, height } = spread(graph(many(60), [["n000", "n001"], ["n000", "n002"]]));
    expect(nodes).toHaveLength(60);
    for (const node of nodes) {
      expect(node.x).toBeGreaterThanOrEqual(0);
      expect(node.x).toBeLessThanOrEqual(width);
      expect(node.y).toBeGreaterThanOrEqual(0);
      expect(node.y).toBeLessThanOrEqual(height);
    }
    const closest = Math.min(...nodes.flatMap((a, i) => nodes.slice(i + 1).map((b) => apart(a, b))));
    expect(closest).toBeGreaterThan(24);
  });

  it("keeps linked notes nearer to each other than to the rest", () => {
    const { nodes } = spread(graph(["a", "b", "c", "d"], [["a", "b"], ["c", "d"]]));
    const [a, b, c, d] = nodes;
    expect(apart(a!, b!)).toBeLessThan(Math.min(apart(a!, c!), apart(a!, d!)));
    expect(apart(c!, d!)).toBeLessThan(Math.min(apart(c!, a!), apart(c!, b!)));
  });

  it("draws the most linked notes when there are too many, with no line to a note left out", () => {
    const { nodes, lines, more } = spread(graph(many(305), [["n304", "n303"], ["n304", "n302"], ["n304", "n000"]]));
    expect(nodes).toHaveLength(300);
    expect(more).toBe(5);
    expect(nodes.map((node) => node.name)).toEqual(expect.arrayContaining(["n304", "n303", "n302", "n000"]));
    expect(lines).toHaveLength(3);
    expect(lines.every(([from, to]) => nodes.includes(from) && nodes.includes(to))).toBe(true);
  });

  it("answers an empty drawing for a folder with no notes", () => {
    expect(spread(graph([]))).toMatchObject({ nodes: [], lines: [], more: 0 });
  });
});

describe("toward", () => {
  const node = (name: string, x: number, y: number) => ({ path: name, name, step: 0, missing: false, x, y });
  const [mid, right, far, up] = [node("mid", 100, 100), node("right", 160, 110), node("far", 300, 100), node("up", 105, 20)];
  const all = [mid, right, far, up];

  it("goes to the nearest note on that side, and stays at the last one", () => {
    expect(toward(all, mid, "ArrowRight")).toBe(right);
    expect(toward(all, mid, "ArrowUp")).toBe(up);
    expect(toward(all, mid, "ArrowLeft")).toBe(mid);
    expect(toward(all, far, "ArrowRight")).toBe(far);
  });
});
