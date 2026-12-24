import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import type { createSaver } from "../save/saver";

/**
 * Puts an earlier text of the note in place as one undo step. The text it replaces is saved and
 * kept first. Nothing when done, or when the save met a conflict that the note's bar now asks about.
 */
export async function restore(
  engine: Engine,
  saver: ReturnType<typeof createSaver>,
  at: string,
  text: string,
  put: (text: string) => unknown,
): Promise<string | undefined> {
  if (!(await saver.save(at))) {
    return saver.problem(at)?.kind === "changed" ? undefined : "Not restored. Your latest text could not be saved first.";
  }
  try {
    await engine.call("keep_history", { path: at });
  } catch (error) {
    return `Not restored. ${reason(error)}`;
  }
  put(text);
}
