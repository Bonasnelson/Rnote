// The note types of the folder, edited as a draft and written only on Save. No DOM.
import { get, writable } from "svelte/store";
import type { EngineError } from "../../../contract/types/EngineError";
import type { NoteType } from "../../../contract/types/NoteType";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import { clean } from "./logic";

export type Types = {
  status: "loading" | "ready" | "failed";
  types: NoteType[];
  /** The draft differs from what was last read or written. */
  dirty: boolean;
  /** Why types.json could not be read. Nothing is written while it stands. */
  problem: string | null;
  /** types.json changed outside under this draft. */
  conflict: boolean;
  error: string | null;
  /** Changes with every read and write, for screens that show the types. */
  version: string;
};

export type TypeStore = ReturnType<typeof createTypes>;

const empty: Types = { status: "loading", types: [], dirty: false, problem: null, conflict: false, error: null, version: "" };

export function createTypes(engine: Engine) {
  const state = writable<Types>(empty);
  const set = (changes: Partial<Types>) => state.update((now) => ({ ...now, ...changes }));
  let folder: string | undefined;
  let queue: Promise<unknown> = Promise.resolve();
  function next<T>(run: () => Promise<T>): Promise<T> {
    const done = queue.then(run);
    queue = done.catch(() => {});
    return done;
  }

  async function read() {
    try {
      const list = await engine.call("note_types", {});
      set({ status: "ready", types: list.types, version: list.version, problem: list.problem, dirty: false, conflict: false, error: null });
    } catch (error) {
      set({ status: "failed", error: reason(error) });
    }
  }

  async function write() {
    const { types, version, problem, status } = get(state);
    if (status !== "ready" || problem) return;
    try {
      const list = await engine.call("save_note_types", { types: clean(types), baseVersion: version });
      // Typed while it was on its way: the draft stays, to be saved next.
      if (get(state).types === types) set({ types: list.types, version: list.version, dirty: false, conflict: false, error: null });
      else set({ version: list.version, conflict: false, error: null });
    } catch (thrown) {
      if ((thrown as EngineError).kind === "conflict") set({ conflict: true, error: null });
      else set({ error: reason(thrown) });
    }
  }

  return {
    state: { subscribe: state.subscribe },
    /** Reads the file again, unless a draft of this folder is unsaved. */
    load: (at: string) =>
      next(async () => {
        if (at !== folder) state.set(empty);
        folder = at;
        if (!get(state).dirty) await read();
      }),
    edit(change: (types: NoteType[]) => void) {
      const types = structuredClone(get(state).types);
      change(types);
      set({ types, dirty: true, error: null });
    },
    save: () => next(write),
    discard: () => next(read),
    keepMine: () =>
      next(async () => {
        try {
          const list = await engine.call("note_types", {});
          if (list.problem) return set({ problem: list.problem, conflict: false });
          set({ version: list.version, conflict: false });
        } catch (error) {
          return set({ error: reason(error) });
        }
        await write();
      }),
  };
}
