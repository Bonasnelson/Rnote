// A JSON Canvas board (jsoncanvas.org 1.0). Every edit keeps the fields and entries it does not know.

export type Side = "top" | "right" | "bottom" | "left";
export type Box = { x: number; y: number; width: number; height: number };
export type Card = Box & { id: string; type: string; color?: unknown; text?: unknown; file?: unknown; url?: unknown; label?: unknown };
export type Line = { id: string; fromNode: string; toNode: string; fromSide?: unknown; toSide?: unknown; fromEnd?: unknown; toEnd?: unknown; color?: unknown; label?: unknown };
/** The file as read: its lists may hold anything. `cards` and `lines` give what can be shown. */
export type Board = { nodes: unknown[]; edges: unknown[]; [key: string]: unknown };

type Fields = Record<string, unknown>;
const object = (value: unknown): value is Fields => typeof value === "object" && value !== null && !Array.isArray(value);
const idOf = (value: unknown) => (object(value) ? value.id : undefined);

export const isCanvas = (path: string) => /\.canvas$/i.test(path);

export function parse(text: string): Board | null {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return null;
  }
  if (!object(value)) return null;
  const { nodes = [], edges = [] } = value;
  return Array.isArray(nodes) && Array.isArray(edges) ? { ...value, nodes, edges } : null;
}

export const write = (board: Board) => `${JSON.stringify(board, null, "\t")}\n`;

const isCard = (node: unknown): node is Card =>
  object(node) &&
  typeof node.id === "string" &&
  typeof node.type === "string" &&
  ["x", "y", "width", "height"].every((key) => Number.isFinite(node[key]));

export const cards = (board: Board): Card[] => board.nodes.filter(isCard);

export function lines(board: Board): Line[] {
  const known = new Set(cards(board).map((card) => card.id));
  return board.edges.filter(
    (edge): edge is Line =>
      object(edge) && typeof edge.id === "string" && known.has(edge.fromNode as string) && known.has(edge.toNode as string),
  );
}

export const patch = (board: Board, id: string, changes: Fields): Board => ({
  ...board,
  nodes: board.nodes.map((node) => (idOf(node) === id ? { ...(node as Fields), ...changes } : node)),
});

/** A card or a line; a card takes its lines with it. */
export const remove = (board: Board, id: string): Board => ({
  ...board,
  nodes: board.nodes.filter((node) => idOf(node) !== id),
  edges: board.edges.filter((edge) => !object(edge) || (edge.id !== id && edge.fromNode !== id && edge.toNode !== id)),
});

const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(8)), (byte) => byte.toString(16).padStart(2, "0")).join("");

export function add(board: Board, fields: Fields & { type: string }, at: { x: number; y: number }) {
  let x = Math.round(at.x);
  let y = Math.round(at.y);
  while (cards(board).some((card) => card.x === x && card.y === y)) [x, y] = [x + 24, y + 24];
  const id = newId();
  return { id, board: { ...board, nodes: [...board.nodes, { id, ...fields, x, y, width: 260, height: 140 }] } };
}

const centre = (box: Box) => ({ x: box.x + box.width / 2, y: box.y + box.height / 2 });

/** The side of `from` that faces `to`. */
function facing(from: Box, to: Box): Side {
  const a = centre(from);
  const b = centre(to);
  if (Math.abs(b.x - a.x) >= Math.abs(b.y - a.y)) return b.x >= a.x ? "right" : "left";
  return b.y >= a.y ? "bottom" : "top";
}

const away: Record<Side, [number, number]> = { top: [0, -1], right: [1, 0], bottom: [0, 1], left: [-1, 0] };
const sideOf = (value: unknown, otherwise: Side): Side => (typeof value === "string" && Object.hasOwn(away, value) ? (value as Side) : otherwise);

export function anchor(box: Box, side: Side) {
  const [dx, dy] = away[side];
  return { x: box.x + (box.width / 2) * (1 + dx), y: box.y + (box.height / 2) * (1 + dy) };
}

/** An SVG curve that leaves and arrives straight out of its sides, and the point half way. */
export function curve(from: Box, to: Box, line: { fromSide?: unknown; toSide?: unknown }) {
  const out = sideOf(line.fromSide, facing(from, to));
  const into = sideOf(line.toSide, facing(to, from));
  const a = anchor(from, out);
  const b = anchor(to, into);
  const reach = Math.hypot(b.x - a.x, b.y - a.y) / 2;
  const c = { x: a.x + away[out][0] * reach, y: a.y + away[out][1] * reach };
  const d = { x: b.x + away[into][0] * reach, y: b.y + away[into][1] * reach };
  const middle = { x: (a.x + 3 * c.x + 3 * d.x + b.x) / 8, y: (a.y + 3 * c.y + 3 * d.y + b.y) / 8 };
  return { path: `M ${a.x} ${a.y} C ${c.x} ${c.y}, ${d.x} ${d.y}, ${b.x} ${b.y}`, middle, start: a, end: b };
}

export const path = (from: Box, to: Box, line: { fromSide?: unknown; toSide?: unknown }) => curve(from, to, line).path;

/** A second line the same way, or from a card to itself, changes nothing. */
export function connect(board: Board, from: string, to: string, fromSide?: Side, toSide?: Side): Board {
  const shown = cards(board);
  const a = shown.find((card) => card.id === from);
  const b = shown.find((card) => card.id === to);
  if (!a || !b || a === b || lines(board).some((line) => line.fromNode === from && line.toNode === to)) return board;
  const edge = { id: newId(), fromNode: from, fromSide: fromSide ?? facing(a, b), toNode: to, toSide: toSide ?? facing(b, a) };
  return { ...board, edges: [...board.edges, edge] };
}

export function bounds(boxes: Box[]): Box {
  if (!boxes.length) return { x: 0, y: 0, width: 0, height: 0 };
  const x = Math.min(...boxes.map((box) => box.x));
  const y = Math.min(...boxes.map((box) => box.y));
  return {
    x,
    y,
    width: Math.max(...boxes.map((box) => box.x + box.width)) - x,
    height: Math.max(...boxes.map((box) => box.y + box.height)) - y,
  };
}

// The format's presets 1 to 6, in this app's tag colours.
const presets = ["red", "orange", "pink", "green", "blue", "purple"];

/** A preset or a hex colour; anything else in the file is ignored. */
export function colour(value: unknown): string | undefined {
  if (typeof value !== "string") return undefined;
  if (/^#([0-9a-f]{3}){1,2}$/i.test(value)) return value;
  return /^[1-6]$/.test(value) ? `var(--tag-${presets[Number(value) - 1]})` : undefined;
}
