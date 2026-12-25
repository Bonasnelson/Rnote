import type { Priority } from "../../../contract/types/Priority";
import type { Task } from "../../../contract/types/Task";
import type { TaskChange } from "../../../contract/types/TaskChange";
import type { TaskRef } from "../../../contract/types/TaskRef";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import type { createSaver } from "../save/saver";
import { today } from "../views/logic";

export const priorities: Priority[] = ["highest", "high", "medium", "normal", "low", "lowest"];
const rank = (task: Task) => priorities.indexOf(task.priority);

/** The open tasks by when they are due, and the finished ones, newest first. */
export function groups(tasks: Task[], day: string) {
  const open = tasks
    .filter((task) => !task.done)
    .sort((a, b) => (a.due ?? "").localeCompare(b.due ?? "") || rank(a) - rank(b));
  return {
    inbox: open.filter((task) => task.due === null),
    today: open.filter((task) => task.due !== null && task.due <= day),
    upcoming: open.filter((task) => task.due !== null && task.due > day),
    done: tasks.filter((task) => task.done).sort((a, b) => (b.done_on ?? "").localeCompare(a.done_on ?? "")),
  };
}

/**
 * The task behind the tick box at `index` in a note shown as a page, or null when the boxes
 * do not match the tasks of the note, so that no other task is ticked.
 */
export function boxTask(tasks: Task[], path: string, boxes: boolean[], index: number): Task | null {
  const mine = tasks.filter((task) => task.path === path).sort((a, b) => a.line - b.line);
  if (mine.length !== boxes.length || mine.some((task, at) => task.done !== boxes[at])) return null;
  return mine[index] ?? null;
}

/**
 * Null when written, else why not. Open notes are saved first, and `reread` shows the new
 * file in a note's tab. Waiting for another task may write its note too.
 */
export async function changeTask(
  engine: Engine,
  saver: ReturnType<typeof createSaver>,
  { path, line, raw }: TaskRef,
  change: TaskChange,
  reread: (path: string, shown: string) => Promise<void>,
): Promise<string | null> {
  const paths = [...new Set([path, ...(change.kind === "after" && change.other ? [change.other.path] : [])])];
  const shown = new Map<string, string>();
  for (const at of paths) {
    if (!(await saver.save(at))) return "Not changed. The open note could not be saved first.";
    shown.set(at, saver.text(at));
  }
  try {
    await engine.call("set_task", { path, line, raw, change, today: today() });
  } catch (error) {
    if ((error as { kind?: string }).kind === "conflict") return "Not changed. The task had changed meanwhile.";
    return reason(error);
  }
  for (const at of paths) await reread(at, shown.get(at)!);
  return null;
}
