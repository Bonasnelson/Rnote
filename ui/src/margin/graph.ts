import type { Graph } from "../../../contract/types/Graph";
import type { GraphNode } from "../../../contract/types/GraphNode";
import { title } from "../files/tree";

/** A note where it is drawn: `x` in a 280px wide graph, `row` counted from the top. */
export type Placed = GraphNode & { x: number; row: number };
export type Drawing = {
  /** The current note first, then its neighbours in name order, then theirs, neighbour by neighbour. */
  nodes: Placed[];
  lines: [Placed, Placed][];
  rows: number;
  /** How many neighbours did not fit. */
  more: number;
};

/** A graph is at most 400px high, in rows of 32px. */
const maxRows = 12;
const maxDirect = 10;

/** Where everything goes, or nothing for a note with no neighbours. */
export function draw(graph: Graph, two: boolean): Drawing | undefined {
  const [current, ...others] = graph.nodes;
  const direct = others.filter((node) => node.step === 1);
  if (!current || !direct.length) return;
  const outer = two ? others.filter((node) => node.step === 2) : [];

  const shown = direct.slice(0, maxDirect);
  const left = Math.ceil(shown.length / 2);
  // Each neighbour with the notes that hang from it, on its side.
  const groups = shown.map((node, i) => ({ node, side: i < left ? 0 : 1, hung: [] as GraphNode[] }));
  const long = [left, shown.length - left];
  const near = new Set(graph.edges.flatMap(({ from, to }) => [`${from}\n${to}`, `${to}\n${from}`]));
  for (const node of outer) {
    const group = groups.find((one) => near.has(`${one.node.path}\n${node.path}`));
    if (!group || long[group.side]! >= maxRows - 1) continue;
    group.hung.push(node);
    long[group.side]!++;
  }

  // The current note has a row to itself, in the middle, so its label is clear.
  const most = Math.max(...long);
  const middle = Math.floor(most / 2);
  const centre: Placed = { ...current, x: 140, row: middle };
  const next = long.map((count) => Math.floor((most - count) / 2));
  const place = (node: GraphNode, side: number, x: number): Placed => {
    const row = next[side]!++;
    return { ...node, x: side ? 280 - x : x, row: row < middle ? row : row + 1 };
  };
  const inner: [Placed, Placed][] = [];
  const further: [Placed, Placed][] = [];
  for (const { node, side, hung } of groups) {
    const placed = place(node, side, 72);
    inner.push([centre, placed]);
    for (const one of hung) further.push([placed, place(one, side, 16)]);
  }

  const lines = [...inner, ...further];
  return {
    nodes: [centre, ...lines.map(([, to]) => to)],
    lines,
    rows: most + 1,
    more: direct.length + outer.length - lines.length,
  };
}

/** The same graph once the note at `from` is at `to`, until its links are read again. */
export function renameNode({ nodes, edges }: Graph, from: string, to: string): Graph {
  const follow = (path: string) => (path === from ? to : path);
  return {
    nodes: nodes.map((node) => (node.path === from ? { ...node, path: to, name: title(to) } : node)),
    edges: edges.map((edge) => ({ from: follow(edge.from), to: follow(edge.to) })),
  };
}

/** The note itself and those a line is drawn to. */
export const joined = ({ lines }: Drawing, path: string): Set<string> =>
  new Set([path, ...lines.filter((ends) => ends.some((end) => end.path === path)).flatMap((ends) => ends.map((end) => end.path))]);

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
