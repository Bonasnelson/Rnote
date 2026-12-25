// The database calls of the fake engine: note types, records, queries, views and rules.
// Behaves as contract/scenarios describes; crates/engine/src is the real one.
import type { Assignment } from "../../../contract/types/Assignment";
import type { Automation } from "../../../contract/types/Automation";
import type { Counted } from "../../../contract/types/Counted";
import type { Dashboard } from "../../../contract/types/Dashboard";
import type { EngineError } from "../../../contract/types/EngineError";
import type { Filter } from "../../../contract/types/Filter";
import type { NoteType } from "../../../contract/types/NoteType";
import type { PropertyDef } from "../../../contract/types/PropertyDef";
import type { PropertyKind } from "../../../contract/types/PropertyKind";
import type { Query } from "../../../contract/types/Query";
import type { QueryResult } from "../../../contract/types/QueryResult";
import type { Record as Row } from "../../../contract/types/Record";
import type { Results } from "../../../contract/types/Results";
import type { SavedSearch } from "../../../contract/types/SavedSearch";
import type { View } from "../../../contract/types/View";
import type { Args, Command } from "./engine";

/** What the rest of the fake lends: its notes and how it writes them. */
export type Notes = {
  /** The paths of the notes. */
  paths(): string[];
  text(path: string): string;
  read(path: string): Results["read_note"];
  create(path: string, text: string): Results["create_note"];
  save(path: string, text: string, baseVersion: string): void;
  counted<T>(value: () => T): Counted<T>;
  version(text: string): string;
};

const reject = (error: EngineError): never => {
  throw error;
};
const refuse = (message: string) => reject({ kind: "other", message });
const lower = (text: string) => text.toLowerCase();

const property = (name: string, kind: PropertyKind, options: string[] = []): PropertyDef => ({ name, kind, options });
const type = (name: string, properties: PropertyDef[]): NoteType => ({ name, properties, template: "" });
const starters = (): NoteType[] => [
  type("project", [property("status", "status", ["not started", "active", "on hold", "done"]), property("start", "date"), property("due", "date")]),
  type("meeting", [property("date", "date"), property("attendees", "text")]),
  type("research", [property("source", "url")]),
  type("idea", [property("status", "status", ["new", "exploring", "kept", "dropped"])]),
  type("person", [property("email", "text"), property("company", "text")]),
  type("book", [property("author", "text"), property("status", "status", ["to read", "reading", "done"]), property("rating", "number")]),
  type("task", [property("status", "status", ["to do", "doing", "done"]), property("due", "date"), property("priority", "select", ["low", "medium", "high"])]),
];

/** The day as a number, for a real `YYYY-MM-DD` only. */
function days(value: string): number | null {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return null;
  const at = Date.parse(`${value}T00:00:00Z`);
  return !Number.isNaN(at) && new Date(at).toISOString().slice(0, 10) === value ? at / 86_400_000 : null;
}

/** `today`, `today+7` or a date as a date. */
function resolveDate(value: string, today: string): string | null {
  const relative = value.trim().match(/^today(?:\s*([+-])\s*(\d+))?$/i);
  if (!relative) return days(value) === null ? null : value;
  const base = days(today);
  if (base === null) return null;
  const moved = base + (relative[1] === "-" ? -1 : 1) * Number(relative[2] ?? 0);
  return new Date(moved * 86_400_000).toISOString().slice(0, 10);
}

const computed = (p: PropertyDef) => p.kind === "rollup" || p.kind === "formula";

/** The names in a value that is only wiki links, or null. */
function linkNames(value: string): string[] | null {
  const item = "\\[\\[[^\\[\\]]+\\]\\]";
  if (!new RegExp(`^\\s*${item}(\\s*,\\s*${item})*\\s*$`).test(value)) return null;
  const names = [...value.matchAll(/\[\[([^[\]]+)\]\]/g)].map((m) => m[1]!.split("|")[0]!.split("#")[0]!.trim());
  return names.every(Boolean) ? names : null;
}

function fits(kind: PropertyDef, value: string): boolean {
  if (kind.kind === "relation") return linkNames(value) !== null;
  if (computed(kind)) return true;
  if (kind.kind === "text") return true;
  if (kind.kind === "number") return value.trim() === value && value !== "" && Number.isFinite(Number(value));
  if (kind.kind === "date") return days(value) !== null;
  if (kind.kind === "url") return /^(https?:\/\/|mailto:).+/i.test(value);
  if (kind.kind === "checkbox") return /^(true|false)$/i.test(value);
  return kind.options.some((option) => lower(option) === lower(value));
}

const front = /^---\r?\n(?:([\s\S]*?)\r?\n)?(?:---|\.\.\.)[ \t]*(?:\r?\n|$)/;

// shortcut: flat lines only, without the engine's care for YAML it does not
// understand (duplicate keys, lists, comments). Screens do not depend on it.
function properties(text: string): Map<string, string> {
  const found = new Map<string, string>();
  for (const line of (text.match(front)?.[1] ?? "").split(/\r?\n/)) {
    const entry = line.match(/^([^\s#:-][^:]*):(?:[ \t]+(.*))?$/);
    const value = (entry?.[2] ?? "").trim().replace(/^(["'])(.*)\1$/, "$2");
    if (entry && value !== "") found.set(lower(entry[1]!), value);
  }
  return found;
}

function written(value: string): string {
  if (/[\r\n]/.test(value)) refuse("a value is one line");
  if (!/^[\s"'[{&*!|>%@`#-]|\s$|: | #/.test(value)) return value;
  return /["\\]/.test(value) ? `'${value.replace(/'/g, "''")}'` : `"${value}"`;
}

/** `text` with one property line set, or removed for no value. */
function setLine(text: string, name: string, value: string | null): string {
  const block = text.match(front)?.[0];
  if (!block) return value === null ? text : `---\n${name}: ${written(value)}\n---\n${text}`;
  const lines = block.split(/(?<=\n)/);
  const end = lines.findLastIndex((line) => /^(---|\.\.\.)/.test(line));
  const at = lines.findIndex((line, i) => i > 0 && i < end && lower(line.split(":")[0]!) === lower(name));
  const eol = block.includes("\r\n") ? "\r\n" : "\n";
  if (value === null) {
    if (at > 0) lines.splice(at, 1);
  } else if (at > 0) lines[at] = `${lines[at]!.split(":")[0]}: ${written(value)}${eol}`;
  else lines.splice(end, 0, `${name}: ${written(value)}${eol}`);
  return lines.join("") + text.slice(block.length);
}

function names(all: string[]) {
  const seen = new Set<string>();
  for (const name of all) {
    if (!/^[\p{L}\p{N}](?:[\p{L}\p{N} _-]*[\p{L}\p{N}_-])?$/u.test(name)) refuse(`"${name}" cannot be used as a name`);
    if (seen.has(lower(name))) refuse(`"${name}" is there twice`);
    seen.add(lower(name));
  }
}

function checkTypes(types: NoteType[]) {
  names(types.map((t) => t.name));
  for (const t of types) {
    names(t.properties.map((p) => p.name));
    for (const p of t.properties) {
      if (["type", "tags"].includes(lower(p.name))) refuse(`"${p.name}" cannot be the name of a property`);
      if ((p.kind === "status" || p.kind === "select") !== p.options.length > 0)
        refuse(`"${p.name}": a status or a select needs options, another kind none`);
    }
  }
}

const noteName = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");

type Key = number | string;

function keyOf(kind: PropertyDef, value: string): Key | null {
  if (!fits(kind, value)) return null;
  if (computed(kind)) return Number.isFinite(Number(value)) ? Number(value) : lower(value);
  if (kind.kind === "number") return Number(value);
  if (kind.kind === "checkbox") return lower(value) === "true" ? 1 : 0;
  if (kind.kind === "status" || kind.kind === "select") return kind.options.findIndex((o) => lower(o) === lower(value));
  return lower(value);
}

/** A missing value sorts last, whichever way the others run. */
function compare(a: Key | null, b: Key | null, descending = false): number {
  if (a === null || b === null) return a === b ? 0 : a === null ? 1 : -1;
  return (a < b ? -1 : a > b ? 1 : 0) * (descending ? -1 : 1);
}

const valueOf = (row: Row, name: string) => row.values.find((v) => v.valid && lower(v.name) === lower(name))?.value ?? null;

function rolled(p: PropertyDef, linked: Row[]): string | null {
  if (p.aggregate === "count") return String(linked.length);
  const all = linked.flatMap((row) => valueOf(row, p.of!) ?? []);
  const round = (n: number) => String(Math.round(n * 1e10) / 1e10);
  const sum = all.reduce((total, v) => total + Number(v), 0);
  const checked = all.filter((v) => lower(v) === "true").length;
  if (p.aggregate === "sum") return round(sum);
  if (p.aggregate === "checked") return String(checked);
  if (p.aggregate === "percent_checked") return linked.length ? String(Math.round((checked * 10_000) / linked.length) / 100) : null;
  if (!all.length) return null;
  if (p.aggregate === "average") return round(sum / all.length);
  // Numbers by size; dates are written so that their text order is their order.
  const sorted = [...all].sort((a, b) => (Number.isFinite(Number(a)) ? Number(a) - Number(b) : a < b ? -1 : 1));
  return p.aggregate === "min" ? sorted[0]! : sorted[sorted.length - 1]!;
}

/** Links both ways, what blocks each record, and the rollups. */
// shortcut: formulas are not worked out here; the engine does that.
function relate(types: NoteType[], rows: Row[], paths: string[]): Row[] {
  const at = new Map(rows.map((row) => [row.path, row]));
  const properties = (row: Row) => types.find((t) => t.name === row.note_type)!.properties;
  const led = (name: string) => {
    const wanted = lower(name.replace(/^\/|\.md$/gi, ""));
    const found = paths
      .filter((path) => {
        const bare = lower(path.slice(0, -3));
        return name.includes("/") ? bare === wanted : bare.split("/").pop() === wanted;
      })
      .sort((a, b) => a.length - b.length || (a < b ? -1 : 1))[0];
    return found === undefined ? undefined : at.get(found);
  };
  for (const row of rows)
    for (const p of properties(row)) {
      const written = p.kind === "relation" ? valueOf(row, p.name) : null;
      if (written === null) continue;
      const linked = [...new Set(linkNames(written)!.map(led))].filter(
        (other): other is Row => !!other && lower(other.note_type) === lower(p.target ?? ""),
      );
      row.links.push({ name: p.name, paths: linked.map((other) => other.path) });
      for (const other of p.depends ? linked : [])
        if (lower(valueOf(other, p.depends!.property) ?? "") !== lower(p.depends!.done) && !row.blocked_by.includes(other.path))
          row.blocked_by.push(other.path);
    }
  const forward = new Map(rows.map((row) => [row.path, [...row.links]]));
  for (const t of types)
    for (const p of t.properties.filter((p) => p.kind === "relation"))
      for (const row of rows.filter((row) => row.note_type === t.name))
        for (const path of forward.get(row.path)!.find((link) => link.name === p.name)?.paths ?? []) {
          const other = at.get(path)!;
          const name = `${t.name}.${p.name}`;
          const entry = other.links.find((link) => link.name === name);
          if (entry) entry.paths.push(row.path);
          else other.links.push({ name, paths: [row.path] });
        }
  const needs = (row: Row) =>
    properties(row)
      .filter((p) => p.depends)
      .flatMap((p) => row.links.find((link) => link.name === p.name)?.paths ?? []);
  for (const row of rows) {
    const seen = new Set<string>();
    const next = needs(row);
    while (next.length && !row.cycle) {
      const path = next.pop()!;
      if (path === row.path) row.cycle = true;
      else if (!seen.has(path)) {
        seen.add(path);
        next.push(...needs(at.get(path)!));
      }
    }
  }
  for (const row of rows)
    row.values = properties(row).flatMap((p) => {
      if (!computed(p)) return row.values.filter((v) => v.name === p.name);
      if (p.kind === "formula") return [{ name: p.name, value: null, valid: false }];
      const linked = row.links.find((link) => lower(link.name) === lower(p.via ?? ""))?.paths ?? [];
      const value = rolled(p, linked.map((path) => at.get(path)!));
      return value === null ? [] : [{ name: p.name, value, valid: true }];
    });
  return rows;
}

function run(types: NoteType[], records: Row[], query: Query, today: string): QueryResult {
  const kind = types.find((t) => lower(t.name) === lower(query.note_type)) ?? refuse(`there is no type "${query.note_type}"`);
  const field = (name: string) => {
    const found = kind.properties.find((p) => lower(p.name) === lower(name));
    if (!found && lower(name) !== "name") refuse(`${kind.name} has no property "${name}"`);
    const text = (row: Row) =>
      found ? (row.values.find((v) => v.valid && lower(v.name) === lower(found.name))?.value ?? null) : noteName(row.path);
    const key = (row: Row) => {
      const value = text(row);
      return value === null ? null : found ? keyOf(found, value) : lower(value);
    };
    return { found, text, key };
  };

  const prepare = (filter: Filter): ((row: Row) => boolean) => {
    if (filter.kind === "not") {
      const test = prepare(filter.filter);
      return (row) => !test(row);
    }
    if (filter.kind !== "is") {
      const tests = filter.filters.map(prepare);
      return filter.kind === "all" ? (row) => tests.every((test) => test(row)) : (row) => tests.some((test) => test(row));
    }
    const { found, text, key } = field(filter.property);
    const { op, value } = filter;
    if (op === "empty") return (row) => text(row) === null;
    if (op === "contains") return (row) => text(row) !== null && lower(text(row)!).includes(lower(value));
    let wanted: Key | null = lower(value);
    if (found?.kind === "date") wanted = resolveDate(value, today);
    else if (found) wanted = keyOf(found, value);
    if (wanted === null) refuse(`"${value}" is not a value of "${filter.property}"`);
    return (row) => {
      const have = key(row);
      if (have === null) return false;
      const order = compare(have, wanted);
      return { equals: order === 0, less: order < 0, at_most: order <= 0, greater: order > 0, at_least: order >= 0 }[op];
    };
  };

  const test = query.filter ? prepare(query.filter) : () => true;
  const sorts = query.sort.map((sort) => ({ ...field(sort.property), descending: sort.descending }));
  const rows = records
    .filter((row) => row.note_type === kind.name && test(row))
    .sort((a, b) => sorts.reduce((order, s) => order || compare(s.key(a), s.key(b), s.descending), 0));

  if (query.group === null || query.group === undefined) return { note_type: kind, rows, groups: [] };
  const by = field(query.group);
  // Every option is a group, so a board has its columns while they are empty.
  const fixed = by.found?.kind === "checkbox" ? ["false", "true"] : (by.found?.options ?? []);
  const groups = fixed.map((value, at) => ({ key: at as Key, value, paths: [] as string[] }));
  const without: string[] = [];
  for (const row of rows) {
    const key = by.key(row);
    if (key === null) {
      without.push(row.path);
      continue;
    }
    const text = by.text(row)!;
    const found = groups.find((group) => lower(group.value) === lower(text));
    if (found) found.paths.push(row.path);
    else groups.push({ key, value: text, paths: [row.path] });
  }
  const sorted = groups.sort((a, b) => compare(a.key, b.key)).map(({ value, paths }) => ({ value, paths }));
  if (without.length) sorted.push({ value: "", paths: without });
  return { note_type: kind, rows, groups: sorted };
}

export function databaseCalls(notes: Notes) {
  let types: NoteType[] | null = null;
  let typesVersion = "";
  let views: View[] = [];
  let dashboards: Dashboard[] = [];
  let rules: Automation[] = [];
  let rulesVersion = "";
  let viewsVersion = "";

  const defined = () => types ?? starters();
  const typeList = () => ({ types: defined(), version: typesVersion, problem: null });
  const viewList = () => ({ views, dashboards, version: viewsVersion, problem: null });

  const stored = (): Row[] =>
    notes
      .paths()
      .sort((a, b) => (lower(a) < lower(b) ? -1 : 1))
      .flatMap((path) => {
        const written = properties(notes.text(path));
        const named = written.get("type");
        const kind = named && defined().find((t) => lower(t.name) === lower(named));
        if (!kind) return [];
        const values = kind.properties.filter((p) => !computed(p)).flatMap((p) => {
          const value = written.get(lower(p.name));
          return value === undefined ? [] : [{ name: p.name, value, valid: fits(p, value) }];
        });
        return [{ path, note_type: kind.name, values, links: [], blocked_by: [], cycle: false }];
      });
  const records = () => relate(defined(), stored(), notes.paths());

  /** The property of the type and the value as it is to be written. */
  function checked(kind: NoteType, name: string, value: string | null, today: string) {
    const found = kind.properties.find((p) => lower(p.name) === lower(name)) ?? refuse(`${kind.name} has no property "${name}"`);
    if (computed(found)) refuse(`${found.name} is worked out, not written`);
    if (value === null || value === "") return { name: found.name, value: null };
    const made = found.kind === "date" ? resolveDate(value, today) : fits(found, value) ? value : null;
    return { name: found.name, value: made ?? refuse(`the value does not fit ${found.name}`) };
  }

  const typeNamed = (name: string) => defined().find((t) => lower(t.name) === lower(name)) ?? refuse(`there is no type "${name}"`);

  /** Refuses a rule that does not fit its type. */
  function usable(rule: Automation) {
    const kind = typeNamed(rule.note_type);
    const day = "2000-01-01"; // any day shows that `today+N` is one
    if (rule.trigger.on === "set" && checked(kind, rule.trigger.property, rule.trigger.value, day).value === null)
      refuse(`${rule.name}: a value is needed`);
    if (!rule.set.length) refuse(`${rule.name}: it sets nothing`);
    const all = rule.set.map(({ name, value }) => checked(kind, name, value, day).name);
    if (new Set(all).size !== all.length) refuse(`${rule.name}: a property is set twice`);
  }

  const fitting = (rule: Automation) => {
    try {
      usable(rule);
      return true;
    } catch {
      return false;
    }
  };

  /** The text after the rules its writing sets off; `before` is null for a new record. */
  function automate(before: string | null, after: string, today: string): string {
    const now = properties(after);
    const old = properties(before ?? "");
    const kind = defined().find((t) => lower(t.name) === lower(now.get("type") ?? ""));
    let text = after;
    for (const rule of rules) {
      if (!kind || lower(rule.note_type) !== lower(kind.name) || !fitting(rule)) continue;
      if (rule.trigger.on === "created") {
        if (before !== null) continue;
      } else {
        const made = checked(kind, rule.trigger.property, rule.trigger.value, today);
        const is = (values: Map<string, string>) => lower(values.get(lower(made.name)) ?? "") === lower(made.value ?? "");
        if (!is(now) || is(old)) continue;
      }
      for (const { name, value } of rule.set) {
        if (before === null && now.has(lower(name))) continue;
        const made = checked(kind, name, value, today);
        text = setLine(text, made.name, made.value);
      }
    }
    return text;
  }

  let searches: SavedSearch[] = [];
  let searchesVersion = "";
  const searchList = () => ({ searches, version: searchesVersion, problem: null });

  const ruleList = () => ({ rules, version: rulesVersion, problem: null });

  return {
    note_types: () => typeList(),
    automations: () => ruleList(),
    save_automations: ({ rules: next, baseVersion }: Args<"save_automations">) => {
      names(next.map((rule) => rule.name));
      next.forEach(usable);
      if (baseVersion !== rulesVersion) reject({ kind: "conflict", version: rulesVersion, theirCopy: null });
      rules = structuredClone(next);
      rulesVersion = notes.version(JSON.stringify(rules));
      return ruleList();
    },
    save_note_types: ({ types: next, baseVersion }: Args<"save_note_types">) => {
      checkTypes(next);
      if (baseVersion !== typesVersion) reject({ kind: "conflict", version: typesVersion, theirCopy: null });
      types = structuredClone(next);
      typesVersion = notes.version(JSON.stringify(types));
      return typeList();
    },
    records: () => notes.counted(records),
    query: ({ query, today }: Args<"query">) => notes.counted(() => run(defined(), records(), query, today)),
    views: () => viewList(),
    save_views: ({ views: next, dashboards: boards, baseVersion }: Args<"save_views">) => {
      names(next.map((view) => view.name));
      names((boards ?? []).map((board) => board.name));
      if (baseVersion !== viewsVersion) reject({ kind: "conflict", version: viewsVersion, theirCopy: null });
      views = structuredClone(next);
      if (boards) dashboards = structuredClone(boards);
      viewsVersion = notes.version(JSON.stringify(views));
      return viewList();
    },
    searches: () => searchList(),
    save_searches: ({ searches: next, baseVersion }: Args<"save_searches">) => {
      names(next.map((search) => search.name));
      if (baseVersion !== searchesVersion) reject({ kind: "conflict", version: searchesVersion, theirCopy: null });
      searches = structuredClone(next);
      searchesVersion = notes.version(JSON.stringify(searches));
      return searchList();
    },
    create_record: ({ noteType, path, values, today }: Args<"create_record">) => {
      const kind = typeNamed(noteType);
      let text = setLine("", "type", kind.name);
      for (const { name, value } of values as Assignment[]) {
        if (value === "") continue;
        const made = checked(kind, name, value, today);
        text = setLine(text, made.name, made.value);
      }
      return notes.create(path, automate(null, text + kind.template, today));
    },
    set_property: ({ path, name, value, baseVersion, today }: Args<"set_property">) => {
      const note = notes.read(path);
      if (note.readOnly) reject({ kind: "read_only" });
      if (baseVersion !== null && baseVersion !== note.version)
        reject({ kind: "conflict", version: note.version, theirCopy: null });
      const named = properties(note.text).get("type") ?? refuse("the note has no type");
      const made = checked(typeNamed(named), name, value, today);
      let text = setLine(note.text, made.name, made.value);
      if (text !== note.text) {
        text = automate(note.text, text, today);
        notes.save(path, text, note.version);
      }
      return { ...note, text, version: notes.version(text) };
    },
  } satisfies { [C in Command]?: (args: never) => unknown };
}
