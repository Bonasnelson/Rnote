// The folder tree as flat rows, so only the visible ones need drawing.
import type { Entry } from "../../../contract/types/Entry";

export const ROW = 28;

/** `path` "" is the row "All notes". `folds`: it has folders to show. */
export type Row = { path: string; name: string; depth: number; folds: boolean; open: boolean; pos: number; size: number };

export const names = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
// A chosen file outside the folder has a Windows path.
const leaf = (path: string) => path.slice(Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")) + 1);
export const title = (path: string) => leaf(path).replace(/\.(md|canvas)$/i, "").replace(/^view::?/, "");

export function rows(entries: readonly Entry[], open: ReadonlySet<string>): Row[] {
  // A folder with no note anywhere below it is noise in a notes list.
  const used = new Set<string>();
  for (const { path, kind } of entries)
    if (kind === "note") for (let i = path.indexOf("/"); i > 0; i = path.indexOf("/", i + 1)) used.add(path.slice(0, i));
  const children = new Map<string, string[]>();
  for (const { path, kind } of entries) {
    if (kind !== "folder" || !used.has(path)) continue;
    const parent = path.slice(0, Math.max(path.lastIndexOf("/"), 0));
    const list = children.get(parent);
    if (list) list.push(path);
    else children.set(parent, [path]);
  }
  const size = (children.get("")?.length ?? 0) + 1;
  const out: Row[] = [{ path: "", name: "All notes", depth: 0, folds: false, open: false, pos: 1, size }];
  const walk = (parent: string, depth: number) => {
    const sorted = (children.get(parent) ?? []).sort((a, b) => names.compare(leaf(a), leaf(b)));
    sorted.forEach((path, i) => {
      const folds = children.has(path);
      const expanded = folds && open.has(path);
      // "All notes" counts as the first of the top rows.
      const before = depth ? 0 : 1;
      out.push({ path, name: leaf(path), depth, folds, open: expanded, pos: i + 1 + before, size: sorted.length + before });
      if (expanded) walk(path, depth + 1);
    });
  };
  walk("", 0);
  return out;
}

/** An element id for each path. It stays with its path, so one on its way out is never taken for another. */
export function idsFor(prefix: string) {
  const given = new Map<string, string>();
  return (path: string) => given.get(path) ?? given.set(path, `${prefix}-${given.size}`).get(path)!;
}

/** The rows to draw for a list scrolled to `top` in a box `height` tall, with a few spare. */
export function shown(total: number, top: number, height: number, row = ROW) {
  const start = Math.max(0, Math.min(total, Math.floor(top / row)) - 5);
  return { start, end: Math.min(total, Math.ceil((top + height) / row) + 5) };
}

/** What a key does on row `index` of the list; null if the list has no use for it. */
export function step(all: readonly Row[], index: number, key: string): { index: number; toggle?: true } | null {
  const last = all.length - 1;
  const row = all[index];
  const to = (i: number) => ({ index: Math.max(0, Math.min(last, i)) });
  switch (key) {
    case "ArrowDown":
      return to(index + 1);
    case "ArrowUp":
      return to(index - 1);
    case "Home":
      return to(0);
    case "End":
      return to(last);
  }
  if (!row) return null;
  if (key === "Enter") return row.folds ? { index, toggle: true } : { index };
  if (key === "ArrowRight") {
    if (row.folds && !row.open) return { index, toggle: true };
    return all[index + 1]?.depth === row.depth + 1 ? to(index + 1) : to(index);
  }
  if (key === "ArrowLeft") {
    if (row.open) return { index, toggle: true };
    for (let i = index - 1; i >= 0; i--) if (all[i]!.depth < row.depth) return to(i);
    return to(index);
  }
  return null;
}
