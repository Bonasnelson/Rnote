// The task calls of the fake engine, after crates/engine/src/task.rs.
import type { Counted } from "../../../contract/types/Counted";
import type { Note } from "../../../contract/types/Note";
import type { Priority } from "../../../contract/types/Priority";
import type { Task } from "../../../contract/types/Task";
import type { TaskChange } from "../../../contract/types/TaskChange";
import type { TaskRef } from "../../../contract/types/TaskRef";
import type { Args } from "./engine";

interface Notes {
  paths(): string[];
  read(path: string): Note;
  save(path: string, text: string, baseVersion: string): void;
  counted<T>(value: () => T): Counted<T>;
  reject(error: { kind: string; [key: string]: unknown }): never;
}

const box = /^([ \t]*(?:>[ \t]*)*(?:[-*+]|\d+[.)])[ \t]+\[)([ xX])\](?=[ \t]|$)/;
const marker = /(?:(📅|⏳|✅)️? *(\d{4}-\d{2}-\d{2})|([🔺⏫🔼🔽⏬])️?|(🔁)️? *([A-Za-z0-9 ,!]*[A-Za-z0-9,!])|(🆔)️? *([\w-]+)|(⛔)️? *([\w, -]*[\w-]))/gu;
const priorities: Record<string, Priority> = { "🔺": "highest", "⏫": "high", "🔼": "medium", "🔽": "low", "⏬": "lowest" };

const DAY = 86_400_000;
const days = (date: string) => {
  const time = Date.parse(`${date}T00:00:00Z`);
  return !Number.isNaN(time) && new Date(time).toISOString().startsWith(date) ? time / DAY : null;
};
const written = (day: number) => new Date(day * DAY).toISOString().slice(0, 10);

/** Each marker of the line with what it says. */
function markers(line: string) {
  return [...line.matchAll(marker)].flatMap((m) => {
    const symbol = m[1] ?? m[3] ?? m[4] ?? m[6] ?? m[8]!;
    const value = m[2] ?? m[5] ?? m[7] ?? m[9] ?? "";
    if (m[1] && days(value) === null) return [];
    return [{ symbol, value, start: m.index, end: m.index + m[0].length }];
  });
}

function parse(line: string) {
  const found = box.exec(line);
  if (!found) return null;
  const marks = markers(line);
  const value = (symbol: string) => marks.find((m) => m.symbol === symbol)?.value ?? null;
  let text = "";
  let from = found[0].length;
  for (const m of marks) {
    text += line.slice(from, m.start);
    from = m.end;
  }
  text += line.slice(from);
  return {
    done: found[2] !== " ",
    text: text.split(/\s+/).filter(Boolean).join(" "),
    due: value("📅"),
    scheduled: value("⏳"),
    done_on: value("✅"),
    priority: marks.map((m) => priorities[m.symbol]).find(Boolean) ?? ("normal" as Priority),
    repeat: value("🔁"),
    id: value("🆔"),
    depends: (value("⛔") ?? "").split(/[, ]+/).filter(Boolean),
  };
}

/** The task lines with their numbers from 1, leaving out front matter and fenced code. */
function lines(text: string): [number, string][] {
  const all = text.split("\n");
  const close = all[0] === "---" ? all.indexOf("---", 1) : -1;
  let fence = "";
  return all.flatMap((line, at): [number, string][] => {
    const opens = /^\s*(```|~~~)/.exec(line)?.[1];
    if (opens && (!fence || opens === fence)) fence = fence ? "" : opens;
    return at > close && !fence && box.test(line) ? [[at + 1, line]] : [];
  });
}

/** The line with the marker of one of these symbols set, or taken out. */
function set(line: string, symbols: string[], text: string | null) {
  const old = markers(line).find((m) => symbols.includes(m.symbol));
  if (old)
    return text === null
      ? line.slice(0, old.start).replace(/ +$/, "") + line.slice(old.end)
      : line.slice(0, old.start) + text + line.slice(old.end);
  if (text === null) return line;
  const trimmed = line.trimEnd();
  const end = trimmed.replace(/ +\^\S+$/, "").length;
  return `${trimmed.slice(0, end)} ${text}${trimmed.slice(end)}`;
}

const value = (line: string, symbol: string, text: string | null) => set(line, [symbol], text === null ? null : `${symbol} ${text}`);
const tick = (line: string, done: boolean) => line.replace(box, `$1${done ? "x" : " "}]`);

/** One turn of a rule such as "every 2 weeks" after the day. */
function next(rule: string, from: number): number | null {
  const found = /^every (?:(\d{1,3}) )?(day|week|month|year)s?$/.exec(rule);
  const count = Number(found?.[1] ?? 1);
  if (!found || count < 1) return null;
  if (found[2] === "day") return from + count;
  if (found[2] === "week") return from + count * 7;
  const at = new Date(from * DAY);
  const month = at.getUTCMonth() + count * (found[2] === "year" ? 12 : 1);
  const last = new Date(Date.UTC(at.getUTCFullYear(), month + 1, 0)).getUTCDate();
  return Date.UTC(at.getUTCFullYear(), month, Math.min(at.getUTCDate(), last)) / DAY;
}

export function taskCalls(notes: Notes) {
  const refuse = (message: string) => notes.reject({ kind: "other", message });

  function changed(line: string, change: TaskChange, today: string): string[] {
    const task = parse(line)!;
    switch (change.kind) {
      case "done": {
        if (change.done === task.done) return [line];
        if (!change.done) return [tick(value(line, "✅", null), false)];
        const done = tick(value(line, "✅", today), true);
        if (task.repeat === null) return [done];
        const rule = task.repeat.replace(/ when done$/, "");
        const old = task.due ?? task.scheduled;
        const base = days(old !== null && rule === task.repeat ? old : today)!;
        const turned = next(rule, base) ?? refuse(`RNotes does not understand the repeat rule "${task.repeat}". Change it or remove it.`);
        const moved = turned - (old === null ? base : days(old)!);
        let after = value(value(line, "✅", null), "🆔", null);
        if (task.due) after = value(after, "📅", written(days(task.due)! + moved));
        if (task.scheduled) after = value(after, "⏳", written(days(task.scheduled)! + moved));
        return [tick(after, false), done];
      }
      case "due":
        if (change.date !== null && days(change.date) === null) refuse(`"${change.date}" is not a date.`);
        return [value(line, "📅", change.date)];
      case "priority": {
        const symbol = Object.keys(priorities).find((key) => priorities[key] === change.priority) ?? null;
        return [set(line, Object.keys(priorities), symbol)];
      }
      case "repeat":
        if (change.rule !== null && next(change.rule.replace(/ when done$/, ""), 0) === null)
          refuse(`RNotes does not understand the repeat rule "${change.rule}".`);
        return [value(line, "🔁", change.rule)];
      case "after":
        return refuse("This change needs the other task.");
    }
  }

  function taskNote(path: string, line: number, raw: string) {
    const note = notes.read(path);
    if (note.readOnly) notes.reject({ kind: "read_only" });
    if (!lines(note.text).some(([at, text]) => at === line && text === raw))
      notes.reject({ kind: "conflict", version: note.version, theirCopy: null });
    return note;
  }

  function write(note: Note, line: number, replacement: string[]): Note {
    const all = note.text.split("\n");
    const at = line - 1;
    if (replacement.length === 2 && all[at - 1] === replacement[0]) replacement = replacement.slice(1);
    all.splice(at, 1, ...replacement);
    const text = all.join("\n");
    if (text === note.text) return note;
    notes.save(note.path, text, note.version);
    return notes.read(note.path);
  }

  function identify(other: TaskRef, waiter: string) {
    const note = taskNote(other.path, other.line, other.raw);
    const waited = parse(other.raw)!;
    const own = parse(waiter)!.id;
    if (own !== null && waited.depends.includes(own)) refuse("That task already waits for this one.");
    if (waited.id !== null) return waited.id;
    const id = Math.random().toString(16).slice(2, 8);
    write(note, other.line, [value(other.raw, "🆔", id)]);
    return id;
  }

  return {
    tasks: () =>
      notes.counted((): Task[] => {
        const read = notes.paths().flatMap((path) => lines(notes.read(path).text).map(([line, raw]) => ({ path, line, raw, ...parse(raw)! })));
        const open = new Map(read.flatMap((t) => (!t.done && t.id !== null ? [[t.id, t.text] as const] : [])));
        return read.map(({ id: _, depends, ...task }) => ({
          ...task,
          waiting: task.done ? [] : depends.flatMap((id) => open.get(id) ?? []),
        }));
      }),
    set_task: ({ path, line, raw, change, today }: Args<"set_task">) => {
      let note = taskNote(path, line, raw);
      if (change.kind !== "after") return write(note, line, changed(raw, change, today));
      let id: string | null = null;
      if (change.other) {
        if (change.other.path === path && change.other.line === line) refuse("A task cannot wait for itself.");
        id = identify(change.other, raw);
        note = taskNote(path, line, raw);
      }
      return write(note, line, [value(raw, "⛔", id)]);
    },
  };
}
