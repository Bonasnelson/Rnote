// What the views screen works out by itself. No DOM, no engine.
import type { Filter } from "../../../contract/types/Filter";
import type { Op } from "../../../contract/types/Op";
import type { Sort } from "../../../contract/types/Sort";

// A view's tab id. No file name can hold a ":".
export const viewTab = (name: string) => `view:${name}`;
export const isView = (tab: string) => tab.startsWith("view:");
export const viewName = (tab: string) => tab.slice(5);

export type Condition = { property: string; op: Op; value: string };
export type Match = "all" | "any";

export function toFilter(match: Match, rows: Condition[]): Filter | null {
  return rows.length ? { kind: match, filters: rows.map((row) => ({ kind: "is", ...row })) } : null;
}

/** The conditions of a filter, or null for one the screen cannot edit without losing part of it. */
export function fromFilter(filter: Filter | null): { match: Match; rows: Condition[] } | null {
  if (!filter) return { match: "all", rows: [] };
  if (filter.kind === "not") return null;
  const rows: Condition[] = [];
  for (const one of filter.kind === "is" ? [filter] : filter.filters) {
    if (one.kind !== "is") return null;
    rows.push({ property: one.property, op: one.op, value: one.value });
  }
  return { match: filter.kind === "any" ? "any" : "all", rows };
}

/** What clicking a column name sorts by next. */
export function nextSort(sort: Sort[], property: string): Sort[] {
  const now = sort[0];
  if (now?.property !== property) return [{ property, descending: false }];
  return now.descending ? [] : [{ property, descending: true }];
}

export function shownColumns<P extends { name: string }>(properties: P[], columns: string[]): P[] {
  if (!columns.length) return properties;
  return columns.flatMap((name) => properties.find((p) => p.name.toLowerCase() === name.toLowerCase()) ?? []);
}

export function today(now = new Date()): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())}`;
}
