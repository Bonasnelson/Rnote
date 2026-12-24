// The whole folder as one graph. No DOM: only where the dots go.
import type { Graph } from "../../../contract/types/Graph";
import type { GraphNode } from "../../../contract/types/GraphNode";

export type Dot = GraphNode & { x: number; y: number };

/** More dots than this would be too slow to place and too crowded to read. */
const most = 300;
/** The length a link likes to have. */
const reach = 90;
/** No two dots come nearer than this, so names and pointer targets stay apart. */
const room = 48;
/** Kept free around the outermost dots for their names. */
const edge = 72;
const rounds = 250;

export function spread(graph: Graph): { nodes: Dot[]; lines: [Dot, Dot][]; width: number; height: number; more: number } {
  const degree = new Map<string, number>();
  for (const path of graph.edges.flatMap(({ from, to }) => [from, to])) degree.set(path, (degree.get(path) ?? 0) + 1);
  const links = (node: GraphNode) => degree.get(node.path) ?? 0;
  const kept = graph.nodes.length > most ? [...graph.nodes].sort((a, b) => links(b) - links(a)).slice(0, most) : graph.nodes;

  // A sunflower of start points: the same folder is always drawn the same way.
  const nodes: Dot[] = kept.map((node, i) => {
    const far = reach * 0.6 * Math.sqrt(i + 0.5);
    return { ...node, x: far * Math.cos(i * 2.39996), y: far * Math.sin(i * 2.39996) };
  });
  const at = new Map(nodes.map((node) => [node.path, node]));
  const lines = graph.edges.flatMap(({ from, to }): [Dot, Dot][] => {
    const a = at.get(from);
    const b = at.get(to);
    return a && b ? [[a, b]] : [];
  });

  // Dots push each other away, links pull them together and the middle holds the loose ones.
  const force = nodes.map(() => ({ x: 0, y: 0 }));
  const index = new Map(nodes.map((node, i) => [node, i]));
  const push = (a: number, b: number, by: (far: number) => number) => {
    const dx = nodes[b]!.x - nodes[a]!.x;
    const dy = nodes[b]!.y - nodes[a]!.y;
    const far = Math.max(Math.hypot(dx, dy), 1);
    const x = (dx / far) * by(far);
    const y = (dy / far) * by(far);
    force[a]!.x -= x;
    force[a]!.y -= y;
    force[b]!.x += x;
    force[b]!.y += y;
  };
  for (let round = 0; round < rounds; round++) {
    nodes.forEach((node, i) => (force[i] = { x: -node.x * 0.2, y: -node.y * 0.2 }));
    for (let a = 0; a < nodes.length; a++) for (let b = a + 1; b < nodes.length; b++) push(a, b, (far) => (reach * reach) / far);
    for (const [a, b] of lines) push(index.get(a)!, index.get(b)!, (far) => -(far * far) / reach);
    const step = reach * (1 - round / rounds) + 1;
    nodes.forEach((node, i) => {
      const long = Math.hypot(force[i]!.x, force[i]!.y);
      const part = long > step ? step / long : 1;
      node.x += force[i]!.x * part;
      node.y += force[i]!.y * part;
    });
  }
  // What the forces left too close is moved apart.
  for (let round = 0, moved = true; moved && round < 100; round++) {
    moved = false;
    for (let a = 0; a < nodes.length; a++)
      for (let b = a + 1; b < nodes.length; b++) {
        const dx = nodes[b]!.x - nodes[a]!.x;
        const dy = nodes[b]!.y - nodes[a]!.y;
        const far = Math.hypot(dx, dy);
        if (far >= room) continue;
        const [ux, uy] = far ? [dx / far, dy / far] : [1, 0];
        const half = (room - far) / 2 + 0.5;
        nodes[a]!.x -= ux * half;
        nodes[a]!.y -= uy * half;
        nodes[b]!.x += ux * half;
        nodes[b]!.y += uy * half;
        moved = true;
      }
  }

  const left = Math.min(0, ...nodes.map((node) => node.x));
  const top = Math.min(0, ...nodes.map((node) => node.y));
  for (const node of nodes) {
    node.x = Math.round(node.x - left + edge);
    node.y = Math.round(node.y - top + edge);
  }
  return {
    nodes,
    lines,
    width: Math.max(0, ...nodes.map((node) => node.x)) + edge,
    height: Math.max(0, ...nodes.map((node) => node.y)) + edge,
    more: graph.nodes.length - nodes.length,
  };
}

/** The dot an arrow key leads to: the nearest on that side, more ahead than aside. */
export function toward(nodes: Dot[], from: Dot, key: string): Dot {
  const [x, y] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[key] ?? [0, 0];
  let best = from;
  let cost = Infinity;
  for (const node of nodes) {
    const ahead = (node.x - from.x) * x! + (node.y - from.y) * y!;
    const aside = Math.abs((node.x - from.x) * y!) + Math.abs((node.y - from.y) * x!);
    if (ahead > 0 && ahead + 2 * aside < cost) [best, cost] = [node, ahead + 2 * aside];
  }
  return best;
}
