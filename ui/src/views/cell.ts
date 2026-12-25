// Setting a property from a table cell, without losing what is typed in that note.
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import type { createSaver } from "../save/saver";
import { today } from "./logic";

/** Null when written, else why not. `reread` shows the new file in the note's tab, if it has one. */
export async function setCell(
  engine: Engine,
  saver: ReturnType<typeof createSaver>,
  path: string,
  name: string,
  value: string | null,
  reread: (path: string, shown: string) => Promise<void>,
): Promise<string | null> {
  if (!(await saver.save(path))) return "Not changed. The open note could not be saved first.";
  const shown = saver.text(path);
  try {
    await engine.call("set_property", { path, name, value, baseVersion: null, today: today() });
  } catch (error) {
    return reason(error);
  }
  await reread(path, shown);
  return null;
}
