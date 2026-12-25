import type { Counted } from "../../../contract/types/Counted";
import type { Entry } from "../../../contract/types/Entry";
import type { NoteTags } from "../../../contract/types/NoteTags";
import type { Task } from "../../../contract/types/Task";
import type { Engine } from "../engine/engine";
import { today } from "../views/logic";

export function addDays(day: string, days: number): string {
  const [year, month, date] = day.split("-").map(Number) as [number, number, number];
  return today(new Date(year, month - 1, date + days));
}

export const dailyPath = (day: string) => `Daily/${day}.md`;
export const dailyText = (day: string) => `# ${day}\n\n`;

/** Creates the note unless there is one; an existing note is never written. True when created. */
export async function makeNote(engine: Engine, path: string, text: string): Promise<boolean> {
  try {
    await engine.call("create_note", { path, text });
    return true;
  } catch (error) {
    if ((error as { kind?: string }).kind === "already_exists") return false;
    throw error;
  }
}

/** What the last 7 days held, today included, and what is still open. */
export function review(tasks: Task[], entries: Entry[], tags: NoteTags[], day: string) {
  const from = addDays(day, -6);
  const within = (at: string) => at >= from && at <= day;
  const next = addDays(day, 7);
  // Overdue, then the next 7 days, then later and undated ones.
  const when = (task: Task) => (task.due === null || task.due > next ? 2 : task.due < day ? 0 : 1);
  return {
    done: tasks.filter((task) => task.done && task.done_on !== null && within(task.done_on)),
    open: tasks
      .filter((task) => !task.done)
      .sort((a, b) => when(a) - when(b) || (a.due ?? "9999").localeCompare(b.due ?? "9999")),
    changed: entries
      .filter((entry) => entry.kind === "note" && entry.modified !== undefined && within(today(new Date(entry.modified))))
      .sort((a, b) => b.modified! - a.modified!)
      .map((entry) => entry.path),
    important: tags.filter((note) => note.tags.some((tag) => tag.toLowerCase() === "important")).map((note) => note.path),
  };
}

export type Review = ReturnType<typeof review>;

const link = (path: string) => `[[${path.replace(/\.md$/i, "")}]]`;

/** The review as a note. Tasks are plain lines, so that none counts twice. */
export function reviewText(day: string, found: Review, events: string[] = []): string {
  const task = (one: Task) => `- ${one.text}${!one.done && one.due ? `, due ${one.due}` : ""} (${link(one.path)})`;
  const part = (heading: string, lines: string[]) => `## ${heading}\n\n${lines.join("\n") || "Nothing."}\n`;
  return [
    `# Review ${day}\n`,
    ...(events.length ? [part("Events", events)] : []),
    part("Done", found.done.map(task)),
    part("Open", found.open.map(task)),
    part("Changed notes", found.changed.map((path) => `- ${link(path)}`)),
    part("Important", found.important.map((path) => `- ${link(path)}`)),
  ].join("\n");
}

/** An answer the engine may still be counting. */
export async function ready<T>(ask: () => Promise<Counted<T>>): Promise<T> {
  for (;;) {
    const answer = await ask();
    if (answer.state === "ready") return answer.value;
    if (answer.state === "failed") throw new Error(answer.reason);
    await new Promise((done) => setTimeout(done, 400));
  }
}
