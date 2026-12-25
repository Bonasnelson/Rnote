// What the habits and time screen reads from the daily notes' entries, and how it writes one.
import type { DayLog } from "../../../contract/types/DayLog";
import type { LogChange } from "../../../contract/types/LogChange";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import type { createSaver } from "../save/saver";
import { addDays, dailyPath } from "./logic";

/** Each habit seen in these days once, ticked when today has it. The engine ignores case. */
export function habitList(days: DayLog[], today: string): { name: string; done: boolean }[] {
  const seen = new Map<string, string>();
  for (const day of days) for (const name of day.habits) seen.set(name.toLowerCase(), name);
  const ticked = new Set(days.find((day) => day.date === today)?.habits.map((name) => name.toLowerCase()));
  return [...seen].sort(([a], [b]) => a.localeCompare(b)).map(([key, name]) => ({ name, done: ticked.has(key) }));
}

export type Running = { date: string; start: string; label: string };

/** The time running in today's note or, started before midnight, in yesterday's. */
export function running(days: DayLog[], today: string): Running | null {
  for (const date of [today, addDays(today, -1)]) {
    const open = days.find((day) => day.date === date)?.times.findLast((time) => time.end === null);
    if (open) return { date, start: open.start, label: open.label };
  }
  return null;
}

/** The engine ends only the time running in the same day's note. */
export function startSteps(now: Running | null, today: string, label: string, at: string): [string, LogChange][] {
  const start: [string, LogChange] = [today, { kind: "start", label, at }];
  return now && now.date !== today ? [[now.date, { kind: "stop", at }], start] : [start];
}

export function spent(minutes: number): string {
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  if (!hours) return `${rest} min`;
  return rest ? `${hours} h ${String(rest).padStart(2, "0")} min` : `${hours} h`;
}

export const clockNow = (now = new Date()) => `${String(now.getHours()).padStart(2, "0")}:${String(now.getMinutes()).padStart(2, "0")}`;

type Saver = Pick<ReturnType<typeof createSaver>, "save" | "text">;

/** Writes one entry in the day's note, saving it first if it is open. Returns why not, or null. */
export async function changeLog(
  engine: Engine,
  saver: Saver,
  date: string,
  change: LogChange,
  reread: (path: string, shown: string) => Promise<void>,
): Promise<string | null> {
  const path = dailyPath(date);
  if (!(await saver.save(path))) return "Not changed. The open note could not be saved first.";
  const shown = saver.text(path);
  try {
    await engine.call("log", { date, change });
  } catch (error) {
    return reason(error);
  }
  await reread(path, shown);
  return null;
}
