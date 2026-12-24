// The file list as flat rows, so only the visible ones need drawing.
import type { Entry } from "../../../contract/types/Entry";

export const ROW = 28;

export type Row = { path: string; name: string; kind: Entry["kind"]; depth: number; open: boolean; pos: number; size: number };

const names = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
const leaf = (path: string) => path.slice(path.lastIndexOf("/") + 1);
export const title = (path: string) => leaf(path).replace(/\.md$/i, "");

export function rows(entries: readonly Entry[], open: ReadonlySet<string>): Row[] {
  // A folder with no note anywhere below it is noise in a notes list.
  const used = new Set<string>();
  for (const { path, kind } of entries)
    if (kind === "note") for (let i = path.indexOf("/"); i > 0; i = path.indexOf("/", i + 1)) used.add(path.slice(0, i));
  const children = new Map<string, Entry[]>();
  for (const entry of entries) {
    if (entry.kind === "folder" && !used.has(entry.path)) continue;
    const parent = entry.path.slice(0, Math.max(entry.path.lastIndexOf("/"), 0));
    const list = children.get(parent);
    if (list) list.push(entry);
    else children.set(parent, [entry]);
  }
  const out: Row[] = [];
  const walk = (parent: string, depth: number) => {
    const sorted = (children.get(parent) ?? []).sort((a, b) =>
      a.kind === b.kind ? names.compare(title(a.path), title(b.path)) : a.kind === "folder" ? -1 : 1,
    );
    sorted.forEach(({ path, kind }, i) => {
      const expanded = kind === "folder" && open.has(path);
      const name = kind === "note" ? title(path) : leaf(path);
      out.push({ path, kind, depth, name, open: expanded, pos: i + 1, size: sorted.length });
      if (expanded) walk(path, depth + 1);
    });
  };
  walk("", 0);
  return out;
}

/** The rows to draw for a list scrolled to `top` in a box `height` tall, with a few spare. */
export function shown(total: number, top: number, height: number) {
  const start = Math.max(0, Math.min(total, Math.floor(top / ROW)) - 5);
  return { start, end: Math.min(total, Math.ceil((top + height) / ROW) + 5) };
}

/** What a key does on row `index` of the list; null if the list has no use for it. */
export function step(all: readonly Row[], index: number, key: string): { index: number; toggle?: true; open?: true } | null {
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
  if (key === "Enter") return row.kind === "folder" ? { index, toggle: true } : { index, open: true };
  if (key === "ArrowRight") {
    if (row.kind === "folder" && !row.open) return { index, toggle: true };
    return all[index + 1]?.depth === row.depth + 1 ? to(index + 1) : to(index);
  }
  if (key === "ArrowLeft") {
    if (row.open) return { index, toggle: true };
    for (let i = index - 1; i >= 0; i--) if (all[i]!.depth < row.depth) return to(i);
    return to(index);
  }
  return null;
}
