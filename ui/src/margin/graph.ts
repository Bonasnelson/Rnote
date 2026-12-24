import type { Graph } from "../../../contract/types/Graph";
import type { GraphNode } from "../../../contract/types/GraphNode";

/** A note where it is drawn: `x` in a 280px wide graph, `row` counted from the top. */
export type Placed = GraphNode & { x: number; row: number };
export type Drawing = {
  /** The current note first, then its neighbours in name order, then theirs. */
  nodes: Placed[];
  lines: [Placed, Placed][];
  rows: number;
  /** How many neighbours did not fit. */
  more: number;
};

/** A graph is at most 400px high, in rows of 32px. */
const maxRows = 12;
const maxDirect = 10;
const maxNodes = 30;

/** Where everything goes, or nothing for a note with no neighbours. */
export function draw(graph: Graph, two: boolean): Drawing | undefined {
  const [current, ...others] = graph.nodes;
  const direct = others.filter((node) => node.step === 1);
  if (!current || !direct.length) return;
  const outer = two ? others.filter((node) => node.step === 2) : [];

  // The current note has a row to itself, in the middle, so its label is clear.
  const shown = direct.slice(0, maxDirect);
  const left = Math.ceil(shown.length / 2);
  const middle = Math.floor(left / 2);
  const centre: Placed = { ...current, x: 140, row: middle };
  const inner = shown.map((node, i): Placed => {
    const place = i < left ? i : i - left;
    return { ...node, x: i < left ? 72 : 208, row: place < middle ? place : place + 1 };
  });
  const nodes = [centre, ...inner];
  const lines = inner.map((node): [Placed, Placed] => [centre, node]);

  const joined = new Set(graph.edges.flatMap(({ from, to }) => [`${from}\n${to}`, `${to}\n${from}`]));
  for (const node of outer) {
    if (nodes.length >= maxNodes) break;
    const parent = inner.find((near) => joined.has(`${near.path}\n${node.path}`));
    if (!parent) continue;
    const x = parent.x < centre.x ? 16 : 264;
    const taken = new Set(nodes.filter((placed) => placed.x === x).map((placed) => placed.row));
    // Beside its neighbour, or the next free row below it, or above.
    const rows = Array.from({ length: maxRows }, (_, i) => (parent.row + i) % maxRows);
    const row = rows.find((free) => !taken.has(free));
    if (row === undefined) continue;
    const placed = { ...node, x, row };
    nodes.push(placed);
    lines.push([parent, placed]);
  }

  return {
    nodes,
    lines,
    rows: Math.max(...nodes.map((node) => node.row)) + 1,
    more: direct.length + outer.length - (nodes.length - 1),
  };
}

/** The dot an arrow key leads to: up and down in its column, left and right to the next one. */
export function move(nodes: Placed[], from: Placed, key: string): Placed {
  const by = key === "ArrowUp" || key === "ArrowLeft" ? -1 : 1;
  if (key === "ArrowUp" || key === "ArrowDown") {
    const column = nodes.filter((node) => node.x === from.x && (node.row - from.row) * by > 0);
    return column.sort((a, b) => (a.row - b.row) * by)[0] ?? from;
  }
  if (key !== "ArrowLeft" && key !== "ArrowRight") return from;
  const beside = nodes.filter((node) => (node.x - from.x) * by > 0);
  const far = (node: Placed) => [Math.abs(node.x - from.x), Math.abs(node.row - from.row)] as const;
  return beside.sort((a, b) => far(a)[0] - far(b)[0] || far(a)[1] - far(b)[1])[0] ?? from;
}

/** A dot's label: 18 characters at most. */
export function label({ name, missing }: Pick<GraphNode, "name" | "missing">): string {
  const room = missing ? 8 : 18;
  const letters = [...name];
  const short = letters.length > room ? `${letters.slice(0, room - 1).join("")}…` : name;
  return missing ? `${short} (missing)` : short;
}
