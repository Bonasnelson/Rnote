// The open folder and its list, kept up to date from the engine's events.
import type { Entry } from "../../../contract/types/Entry";
import type { Engine } from "../engine/engine";
import { reason } from "./problems";

export type Library = {
  path: string;
  status: "none" | "reading" | "ready" | "unreadable" | "lost";
  reason: string;
  entries: Entry[];
};

export function createLibrary(engine: Engine, changed: (state: Library) => void) {
  let state: Library = { path: "", status: "reading", reason: "", entries: [] };
  const set = (next: Partial<Library>) => changed((state = { ...state, ...next }));
  // A folder that was read once is "lost" and keeps its list: no note counts as deleted.
  let read = false;
  const failed = (error: unknown) => set({ status: read ? "lost" : "unreadable", reason: reason(error) });

  async function list() {
    const path = state.path;
    const entries = await engine.call("list_entries", {});
    if (path !== state.path) return;
    read = true;
    set({ entries, status: "ready", reason: "" });
  }

  // A note's new text changes its card. Typing saves every second or so, so this is held back.
  let wait: ReturnType<typeof setTimeout> | undefined;
  let again = false;
  function touched() {
    if (wait !== undefined) return void (again = true);
    void list().catch(failed);
    wait = setTimeout(() => {
      wait = undefined;
      const due = again;
      again = false;
      if (due) touched();
    }, 2000);
  }

  const stops = [
    engine.on("note_changed", touched),
    engine.on("list_changed", () => void list().catch(failed)),
    engine.on("folder_unavailable", ({ message }) => set({ status: "lost", reason: message })),
  ];

  /** The engine does not report a note it was asked to make, so the list is read again. */
  const making: Engine = {
    on: (event, handler) => engine.on(event, handler),
    async call(command, args) {
      const made = await engine.call(command, args);
      if (command === "create_note" || command === "create_record" || command === "log") await list().catch(failed);
      return made;
    },
  };

  return {
    engine: making,
    /** Null when there is no folder to open: notes are then only drafts. */
    async open(path: string | null) {
      if (path === null) return set({ status: "none" });
      if (path !== state.path) {
        read = false;
        set({ path, entries: [], status: "reading", reason: "" });
      }
      try {
        await engine.call("open_folder", { path });
        await list();
      } catch (error) {
        if (path === state.path) failed(error);
      }
    },
    refresh: () => list().catch(failed),
    /** A note's file was written, here or by another program. */
    touched,
    close() {
      clearTimeout(wait);
      again = false;
      stops.forEach((stop) => stop());
    },
  };
}

/** Why the file list has no folder to show. */
export const folderProblem = ({ path, status, reason }: Library) =>
  status === "unreadable" ? `Can't read ${path}. ${reason}` : undefined;

/** What the note area says with no note open, and the way out it offers. */
export function emptyPage({ path, status, reason, entries }: Library): { text: string; fix?: "new" | "retry" } | undefined {
  if (status === "reading") return;
  if (status === "none" || status === "unreadable") return { text: "No note open. Ctrl+N writes a new one.", fix: "new" };
  if (status === "lost")
    return { text: `Can't reach ${path}. RNotes has deleted no note, and keeps what you type. ${reason}`, fix: "retry" };
  if (!entries.length) return { text: "This folder has no notes. Ctrl+N writes the first one.", fix: "new" };
  return { text: "No note open. Choose one in Notes, or Ctrl+N writes a new one.", fix: "new" };
}
