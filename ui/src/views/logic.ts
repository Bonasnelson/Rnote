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

/** The wiki links of a relation value, each as written and the note name it names. */
export function written(value: string): { link: string; name: string }[] {
  return [...value.matchAll(/\[\[([^[\]]+)\]\]/g)].map((found) => ({ link: found[0], name: found[1]!.split("|")[0]!.split("#")[0]!.trim() }));
}

/** Whether a written name can mean this note: by its path if it has one, else by its file name. */
export function leads(name: string, path: string): boolean {
  const wanted = name.replace(/^\/|\.md$/gi, "").toLowerCase();
  const bare = path.replace(/\.md$/i, "").toLowerCase();
  return wanted.includes("/") ? bare === wanted : bare.split("/").pop() === wanted;
}

/** The link to write for a note: its whole path, so it means no other. Null if a link cannot say it. */
export function linkTo(path: string): string | null {
  const bare = path.replace(/\.md$/i, "");
  return /[[\]|#]/.test(bare) ? null : `[[${bare}]]`;
}

// A dashboard's tab is a view tab with a second ":", so what holds for one holds for the other.
export const dashboardTab = (name: string) => `view::${name}`;
export const isDashboard = (tab: string) => tab.startsWith("view::");
export const dashboardName = (tab: string) => tab.slice(6);

const DAY = 86_400_000;
/** A `YYYY-MM-DD` value as a count of days, or null if it is not a real date. */
export function dayNumber(value: string | null | undefined): number | null {
  if (!value || !/^\d{4}-\d{2}-\d{2}$/.test(value)) return null;
  const at = Date.parse(`${value}T00:00:00Z`);
  return Number.isNaN(at) || new Date(at).toISOString().slice(0, 10) !== value ? null : at / DAY;
}
export const dayText = (day: number) => new Date(day * DAY).toISOString().slice(0, 10);

export function addMonths(month: string, by: number): string {
  const [year, number] = month.split("-").map(Number);
  return new Date(Date.UTC(year!, number! - 1 + by, 1)).toISOString().slice(0, 7);
}

/** The days of a `YYYY-MM` month in whole weeks, Monday first. */
export function monthWeeks(month: string): string[][] {
  const first = dayNumber(`${month}-01`)!;
  const last = dayNumber(`${addMonths(month, 1)}-01`)! - 1;
  const weeks: string[][] = [];
  // Day 0 was a Thursday.
  for (let day = first - ((first + 3) % 7); day <= last; day += 7) weeks.push(Array.from({ length: 7 }, (_, i) => dayText(day + i)));
  return weeks;
}

/** What a card says about a record: its shown values, links by name. */
export function facts(row: { values: { name: string; value: string | null }[] }, columns: { name: string; kind: string }[]) {
  return columns.flatMap((column) => {
    const value = row.values.find((one) => one.name === column.name)?.value;
    if (!value) return [];
    const links = column.kind === "relation" ? written(value).map((one) => one.name.split("/").pop()).join(", ") : "";
    const text = column.kind === "checkbox" ? (value.toLowerCase() === "true" ? "yes" : "no") : links || value;
    return [{ name: column.name, text }];
  });
}
