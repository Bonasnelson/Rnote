// What must be answered before a tab, a folder or the app lets go of a note.
import { reason } from "../files/problems";
import { title } from "../files/tree";
import type { createSaver } from "../save/saver";

export type Choice =
  | "save" | "save_copy" | "keep" | "save_again" | "discard" | "copy_all" | "delete" | "rename" | "close" | "cancel";
export type Question = {
  heading: string;
  body: string;
  choices: { id: Choice; label: string }[];
  /** Has the focus first. Never a choice that discards text. */
  focus: Choice;
};

const cancel = { id: "cancel", label: "Cancel" } as const;

/** A draft has no file: "drop" its tab and text, "saved" once it has one, or "keep" the tab. */
export async function letGoDraft({
  name,
  text,
  ask,
  save,
}: {
  name: string;
  text: string;
  ask: (question: Question) => Promise<Choice>;
  /** False if the person cancelled, or it could not be written. */
  save: () => Promise<boolean>;
}): Promise<"drop" | "saved" | "keep"> {
  if (!text) return "drop";
  const answer = await ask({
    heading: `Save “${name}”?`,
    body: "It has no file yet. “Don't save” deletes its text.",
    choices: [{ id: "save", label: "Save" }, { id: "discard", label: "Don't save" }, cancel],
    focus: "save",
  });
  if (answer === "discard") return "drop";
  return answer === "save" && (await save()) ? "saved" : "keep";
}

/**
 * Returns the path the note now has once nothing of it can be lost, or null to keep its tab.
 * "Save a copy" moves the note, which `moved` passes on to the tab.
 */
export async function letGo(
  saver: ReturnType<typeof createSaver>,
  path: string,
  {
    ask,
    moved,
    copy,
  }: {
    ask: (question: Question) => Promise<Choice>;
    moved: (from: string, to: string) => void;
    copy: (text: string) => Promise<void>;
  },
): Promise<string | null> {
  for (;;) {
    const stuck = await saver.settle(path);
    if (!stuck) return path;
    const name = title(path);
    const why = stuck.error && reason(stuck.error);
    if (stuck.kind === "gone") {
      const answer = await ask({
        heading: `Close “${name}”?`,
        body: ["The file is gone and its text is saved nowhere else.", why].filter(Boolean).join(" "),
        choices: [{ id: "save_again", label: "Save again" }, { id: "discard", label: "Discard text" }, cancel],
        focus: "cancel",
      });
      if (answer === "save_again") await saver.saveAgain(path);
      else if (answer !== "discard") return null;
      else {
        await saver.discard(path);
        return path;
      }
      continue;
    }
    const heading = `“${name}” is not saved`;
    const answer = await ask({
      heading,
      body: `${why ?? (stuck.outside ? "Another program changed this note." : "The restored text has not been saved.")} Keep for later stores your text in RNotes and brings it back when this folder next opens.`,
      choices: [{ id: "save_copy", label: "Save a copy" }, { id: "keep", label: "Keep for later" }, cancel],
      focus: "save_copy",
    });
    if (answer === "save_copy") {
      const to = await saver.saveCopy(path);
      if (to) {
        moved(path, to);
        path = to;
      }
    } else if (answer !== "keep") return null;
    else if (await saver.keepForLater(path)) return path;
    else {
      const last = await ask({
        heading,
        body: "No recovery copy could be written either. RNotes stays open so your text is not lost.",
        choices: [{ id: "copy_all", label: "Copy all text" }, cancel],
        focus: "copy_all",
      });
      if (last === "copy_all") await copy(saver.text(path));
      return null;
    }
  }
}
