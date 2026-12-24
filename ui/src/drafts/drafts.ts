// Notes that have no file yet. No DOM: only timers, the shell and the engine.
import type { Engine } from "../engine/engine";
import { nameProblem } from "../files/problems";
import type { Draft, Shell } from "../start/shell";

/** The editor's document, turned into a string only when it is written. */
type Text = { toString(): string };

// A draft's tab id. No file name can hold a "|".
export const draftTab = (id: number) => `|${id}`;
export const isDraft = (tab: string) => tab.startsWith("|");
export const draftId = (tab: string) => Number(tab.slice(1));
export const draftName = (id: number) => (id > 1 ? `Untitled ${id}` : "Untitled");

/** Where "Save as" puts a note: inside the open folder that one stays, else the file's own folder opens. */
export function saveTarget(open: string | null, picked: string) {
  const file = /\.md$/i.test(picked) ? picked : `${picked}.md`;
  const root = open && `${open.replace(/\\+$/, "")}\\`;
  // Windows ignores letter case in paths.
  if (root && file.toLowerCase().startsWith(root.toLowerCase())) {
    return { folder: open, path: file.slice(root.length).replaceAll("\\", "/") };
  }
  const cut = file.lastIndexOf("\\");
  const parent = file.slice(0, cut);
  // "C:" alone would mean the current directory of that drive.
  return { folder: /^[a-z]:$/i.test(parent) ? `${parent}\\` : parent, path: file.slice(cut + 1) };
}

/** Writes a draft as a new note. The draft goes only once the note is on disk. */
export async function writeDraft(engine: Engine, drafts: ReturnType<typeof createDrafts>, id: number, file: string) {
  const written = drafts.text(id) ?? "";
  try {
    const { version } = await engine.call("create_note", { path: file, text: written });
    // Typed while the file was written.
    const now = drafts.text(id) ?? written;
    drafts.drop(id);
    return { version, written, now };
  } catch (error) {
    return { problem: `Not saved. ${nameProblem(error, file)}` };
  }
}

export function createDrafts(shell: Pick<Shell, "loadDrafts" | "saveDrafts">) {
  const drafts = new Map<number, { text: Text; cursor: number }>();
  /** False until what is on disk has been read: writing before that would erase it. */
  let read = false;
  let changes = 0;
  let written = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let writing: Promise<void> | undefined;

  const free = () => Math.max(0, ...drafts.keys()) + 1;
  function adopt(found: Draft[]) {
    for (const { id, text, cursor } of found) drafts.set(drafts.has(id) ? free() : id, { text, cursor });
    read = true;
  }
  const list = (): Draft[] => [...drafts].map(([id, { text, cursor }]) => ({ id, text: text.toString(), cursor }));

  function soon(delay: number) {
    timer ??= setTimeout(() => {
      timer = undefined;
      void write();
    }, delay);
  }

  /** One write at a time, of the whole list. */
  function write() {
    return (writing ??= (async () => {
      const upTo = changes;
      try {
        if (!read) adopt(await shell.loadDrafts());
        await shell.saveDrafts(list());
        written = upTo;
      } catch (error) {
        console.warn(error);
      }
      writing = undefined;
      if (changes > written) soon(written === upTo ? 300 : 1000);
    })());
  }

  function changed() {
    changes++;
    soon(300);
  }

  return {
    async load() {
      adopt(await shell.loadDrafts());
    },
    list,
    text: (id: number) => drafts.get(id)?.text.toString(),
    add() {
      const id = free();
      drafts.set(id, { text: "", cursor: 0 });
      changed();
      return id;
    },
    edit(id: number, text: Text) {
      const draft = drafts.get(id);
      if (!draft) return;
      draft.text = text;
      changed();
    },
    place(id: number, cursor: number) {
      const draft = drafts.get(id);
      if (!draft || draft.cursor === cursor) return;
      draft.cursor = cursor;
      changed();
    },
    drop(id: number) {
      if (drafts.delete(id)) changed();
    },
    /** Writes now. True once every draft is on disk. */
    async flush() {
      await writing;
      while (changes > written) {
        clearTimeout(timer);
        timer = undefined;
        const before = written;
        await write();
        if (written === before) return false;
      }
      return true;
    },
  };
}
