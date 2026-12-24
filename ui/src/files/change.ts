// Renaming and deleting a note: what is asked, in what order, and what stops it.
import type { Counted } from "../../../contract/types/Counted";
import type { Failure } from "../../../contract/types/Failure";
import type { Renamed } from "../../../contract/types/Renamed";
import type { Choice, Question } from "../dialogs/leave";
import type { Engine } from "../engine/engine";
import { nameProblem, reason } from "./problems";
import { title } from "./tree";

type Ask = (question: Question) => Promise<Choice>;
type Acting = {
  engine: Engine;
  ask: Ask;
  /** Waits for the links to be counted. False if the person gave up. */
  counting: (heading: string) => Promise<boolean>;
  /** Typing in these notes waits; none lets it go on. */
  hold: (paths: string[]) => void;
  /** Saves the note if it is open. False if its text is not on disk. */
  saved: (path: string) => Promise<boolean>;
};

const cancel = { id: "cancel", label: "Cancel" } as const;
const closing = (heading: string, body: string): Question => ({
  heading,
  body,
  choices: [{ id: "close", label: "Close" }],
  focus: "close",
});
const count = (n: number) => `${n} ${n === 1 ? "note" : "notes"}`;

export async function deleteNote(path: string, { engine, ask, counting, hold, saved, deleted }: Acting & {
  deleted: (path: string) => void;
}) {
  const name = title(path);
  const stop = (body: string) => ask(closing(`Can't delete “${name}”`, body));
  const heading = `Delete “${name}”?`;
  try {
    let found = await engine.call("delete_preview", { path });
    while (found.state === "counting") {
      if (!(await counting(heading))) return;
      found = await engine.call("delete_preview", { path });
    }
    const others = found.state === "ready" ? found.value.filter((p) => p !== path).length : 0;
    let links = others ? `${count(others)} ${others === 1 ? "links" : "link"} to it; those links will show as missing.` : "";
    if (found.state === "failed") links = "Links could not be counted.";
    const answer = await ask({
      heading,
      body: ["It goes to the Recycle Bin.", links].filter(Boolean).join(" "),
      choices: [{ id: "delete", label: "Move to Recycle Bin" }, cancel],
      focus: "cancel",
    });
    if (answer !== "delete") return;
    hold([path]);
    if (!(await saved(path))) return void (await stop("It is not saved. Nothing was deleted."));
    await engine.call("delete_note", { path });
    deleted(path);
  } catch (error) {
    await stop(`${reason(error)} Nothing was deleted.`);
  } finally {
    hold([]);
  }
}

export async function renameNote(path: string, { engine, ask, askName, counting, hold, saved, renamed }: Acting & {
  /** Asks for a name until `check` has nothing against it, or the person gives up. */
  askName: (current: string, check: (name: string) => Promise<string | null>) => Promise<void>;
  renamed: (from: string, done: Renamed) => Promise<void>;
}) {
  const name = title(path);
  const stop = (body: string) => ask(closing(`Can't rename “${name}”`, body));
  let to = "";
  let found: Counted<string[]> | undefined;
  await askName(name, async (typed) => {
    if (!typed.trim()) return "Type a name.";
    const slash = /[\\/]/.exec(typed)?.[0];
    if (slash) return `A file name cannot contain “${slash}”.`;
    // The same folder and the same ".md".
    const next = path.slice(0, path.lastIndexOf("/") + 1) + typed + path.slice(-3);
    if (next === path) return null;
    try {
      found = await engine.call("rename_preview", { path, newPath: next });
      to = next;
      return null;
    } catch (error) {
      return nameProblem(error, next);
    }
  });
  if (!found) return;
  let done: Renamed;
  try {
    const heading = `Rename to “${title(to)}”?`;
    while (found.state === "counting") {
      if (!(await counting(heading))) return;
      found = await engine.call("rename_preview", { path, newPath: to });
    }
    if (found.state === "failed") return void (await stop(`Links could not be counted. ${found.reason}`));
    const others = found.value.filter((p) => p !== path);
    if (others.length) {
      const answer = await ask({
        heading,
        body: `${count(others.length)} that ${others.length === 1 ? "links" : "link"} to it will be updated.`,
        choices: [{ id: "rename", label: "Rename and update links" }, cancel],
        focus: "rename",
      });
      if (answer !== "rename") return;
    }
    const affected = [path, ...others];
    hold(affected);
    for (const at of affected) {
      if (!(await saved(at))) return void (await stop(`“${title(at)}” is not saved. Nothing was renamed.`));
    }
    done = await engine.call("rename_note", { path, newPath: to });
    await renamed(path, done);
  } catch (error) {
    return void (await stop(reason(error)));
  } finally {
    hold([]);
  }
  await reportRename(done, ask);
}

const why = (failed: Failure["reason"]) => {
  if (failed.kind === "read_only") return "read-only";
  if (failed.kind === "conflict") return "changed by another program";
  return reason(failed).replace(/\.$/, "");
};

/** Says which notes a rename could not update; also one that was finished at the start. */
export async function reportRename(done: Renamed, ask: Ask) {
  if (!done.failed.length) return;
  const names = done.failed.map((failed) => `“${title(failed.path)}” (${why(failed.reason)})`).join(", ");
  await ask(closing(`Renamed to “${title(done.path)}”`, `${count(done.updated.length)} updated. Not updated: ${names}.`));
}
