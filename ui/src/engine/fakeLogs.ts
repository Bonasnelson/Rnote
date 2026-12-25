// Habit ticks and time entries of the fake engine, after crates/engine/src/habits.rs.
import type { DayLog } from "../../../contract/types/DayLog";
import type { LogChange } from "../../../contract/types/LogChange";
import type { Note } from "../../../contract/types/Note";
import type { Args } from "./engine";

interface Notes {
  paths(): string[];
  read(path: string): Note;
  create(path: string, text: string): void;
  save(path: string, text: string, baseVersion: string): void;
  reject(error: { kind: string; [key: string]: unknown }): never;
}

const clock = (time: string) => {
  const found = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(time);
  return found ? Number(found[1]) * 60 + Number(found[2]) : null;
};

type Entry = { at: number; habit: string } | { at: number; start: string; end: string | null; label: string };

/** The entries with their line numbers, leaving out front matter and fenced code. */
function entries(text: string): Entry[] {
  const all = text.split("\n").map((line) => line.replace(/\r$/, ""));
  const close = all[0] === "---" ? all.indexOf("---", 1) : -1;
  let fence = "";
  return all.flatMap((line, at): Entry[] => {
    const opens = /^\s*(```|~~~)/.exec(line)?.[1];
    if (opens && (!fence || opens === fence)) fence = fence ? "" : opens;
    const rest = /^\s*[-*+] (.*)$/.exec(line)?.[1]!.trim();
    if (at <= close || fence || rest === undefined) return [];
    const habit = /^habit:\s*(\S.*)$/.exec(rest)?.[1];
    if (habit) return [{ at, habit }];
    const time = /^time:\s*(\d{2}:\d{2})-(\d{2}:\d{2})? +(\S.*)$/.exec(rest);
    if (!time || clock(time[1]!) === null || (time[2] && clock(time[2]) === null)) return [];
    return [{ at, start: time[1]!, end: time[2] ?? null, label: time[3]! }];
  });
}

export function logCalls(notes: Notes) {
  const refuse = (message: string) => notes.reject({ kind: "other", message });
  const day = (date: string) => {
    const read = new Date(`${date}T00:00:00Z`);
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date) || Number.isNaN(read.getTime()) || !read.toISOString().startsWith(date))
      refuse(`"${date}" is not a date.`);
    return read.getTime() / 86_400_000;
  };
  const written = (at: number) => new Date(at * 86_400_000).toISOString().slice(0, 10);
  const existing = (date: string) => notes.paths().find((path) => path.toLowerCase() === `daily/${date}.md`);
  const named = (name: string) => {
    const trimmed = name.trim();
    if (!trimmed || [...trimmed].length > 200 || /\p{Cc}/u.test(trimmed)) refuse("Give a name on one line, at most 200 characters.");
    return trimmed;
  };
  const at = (time: string) => (clock(time) === null ? refuse("Give the time as hours and minutes, such as 09:00.") : time);

  function appended(text: string, line: string) {
    const ending = text.includes("\r\n") ? "\r\n" : "\n";
    const out = `${text}${text && !text.endsWith("\n") ? ending : ""}${line}${ending}`;
    if (entries(out).length === entries(text).length) refuse("This note ends inside a code block. Close it first.");
    return out;
  }

  /** `text` with the running time, if there is one, ended at `end`. */
  function stopped(text: string, end: string) {
    const running = entries(text).findLast((entry) => "label" in entry && entry.end === null);
    if (!running) return null;
    const all = text.split("\n");
    all[running.at] = all[running.at]!.replace(/(time:[^-]*-)/, `$1${end}`);
    return all.join("\n");
  }

  function changed(text: string, change: LogChange) {
    if (change.kind === "habit") {
      const name = named(change.name).toLowerCase();
      const lines = entries(text).flatMap((entry) => ("habit" in entry && entry.habit.toLowerCase() === name ? [entry.at] : []));
      if (change.done) return lines.length ? text : appended(text, `- habit: ${named(change.name)}`);
      const all = text.split(/(?<=\n)/);
      return all.filter((_, i) => !lines.includes(i)).join("");
    }
    if (change.kind === "start") {
      const label = named(change.label);
      const start = at(change.at);
      return appended(stopped(text, start) ?? text, `- time: ${start}- ${label}`);
    }
    return stopped(text, at(change.at)) ?? refuse("No time is running.");
  }

  return {
    logs: ({ from, to }: Args<"logs">) => {
      const [first, last] = [day(from), day(to)];
      if (last < first || last - first > 400) refuse("Ask for at most 400 days, from the earlier date to the later.");
      const days: DayLog[] = [];
      for (let n = first; n <= last; n++) {
        const path = existing(written(n));
        if (!path) continue;
        const found = entries(notes.read(path).text);
        const habits = [...new Set(found.flatMap((entry) => ("habit" in entry ? [entry.habit] : [])))];
        const times = found.flatMap((entry) => {
          if (!("label" in entry)) return [];
          const { start, end, label } = entry;
          const minutes = end === null ? null : (clock(end)! + 1440 - clock(start)!) % 1440;
          return [{ start, end, label, minutes }];
        });
        if (habits.length || times.length) days.push({ date: written(n), habits, times });
      }
      const spent = new Map<string, number>();
      for (const time of days.flatMap((d) => d.times)) spent.set(time.label, (spent.get(time.label) ?? 0) + (time.minutes ?? 0));
      const totals = [...spent]
        .sort(([a], [b]) => (a < b ? -1 : 1))
        .sort(([, a], [, b]) => b - a)
        .map(([label, minutes]) => ({ label, minutes }));
      return { days, totals };
    },
    log: ({ date, change }: Args<"log">) => {
      day(date);
      const path = existing(date);
      const old = path ? notes.read(path) : null;
      // The same start as the interface gives a new daily note.
      const before = old?.text ?? `# ${date}\n\n`;
      const after = changed(before, change);
      const target = path ?? `Daily/${date}.md`;
      if (after !== before) {
        if (old) notes.save(target, after, old.version);
        else notes.create(target, after);
      }
      return notes.read(target);
    },
  };
}
