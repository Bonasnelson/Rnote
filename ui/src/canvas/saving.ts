// One open canvas: its board, undo, and writing it back without overwriting anyone. No DOM.
import { get, writable } from "svelte/store";
import type { EngineError } from "../../../contract/types/EngineError";
import type { Engine } from "../engine/engine";
import * as boards from "./board";
import type { Board } from "./board";

export type Sheet = {
  status: "loading" | "open" | "broken" | "missing" | "failed";
  board: Board;
  readOnly: boolean;
  saving: "saved" | "saving" | "failed";
  /** Another program changed the file under unsaved work. */
  conflict: boolean;
  error?: EngineError;
  /** Where the version that was not chosen went. */
  copy?: string;
};

export type CanvasSheet = ReturnType<typeof createSheet>;

export function createSheet(engine: Engine, path: string) {
  const state = writable<Sheet>({ status: "loading", board: { nodes: [], edges: [] }, readOnly: false, saving: "saved", conflict: false });
  const set = (changes: Partial<Sheet>) => state.update((sheet) => ({ ...sheet, ...changes }));
  let version = "";
  /** Number of the last change, and of the last one that is on disk. */
  let edit = 0;
  let saved = 0;
  let past: Board[] = [];
  let typed: string | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let saving: Promise<void> | undefined;

  const dirty = () => edit > saved;
  const read = () => engine.call("read_canvas", { path });

  async function load() {
    try {
      const disk = await read();
      const board = boards.parse(disk.text);
      version = disk.version;
      edit = saved = 0;
      past = [];
      typed = undefined;
      set({
        status: board ? "open" : "broken",
        board: board ?? { nodes: [], edges: [] },
        readOnly: disk.readOnly !== null,
        saving: "saved",
        conflict: false,
        error: undefined,
      });
    } catch (thrown) {
      const error = thrown as EngineError;
      set({ status: error.kind === "not_found" ? "missing" : "failed", error });
    }
  }

  async function write() {
    while (dirty() && !get(state).conflict) {
      const at = edit;
      set({ saving: "saving" });
      try {
        version = (await engine.call("save_canvas", { path, text: boards.write(get(state).board), baseVersion: version })).version;
        saved = at;
        set({ saving: dirty() ? "saving" : "saved", error: undefined });
      } catch (thrown) {
        const error = thrown as EngineError;
        set({ saving: "failed", conflict: error.kind === "conflict", error: error.kind === "conflict" ? undefined : error });
        return;
      }
    }
  }

  /** One save in flight: whoever asks meanwhile waits for the same one. */
  const send = () => (saving ??= write().finally(() => (saving = undefined)));

  function soon(delay: number) {
    clearTimeout(timer);
    timer = setTimeout(() => void send(), delay);
  }

  /** `run` names a run of typing or nudging: one undo step, written when it pauses. */
  function change(board: Board, run?: string) {
    const sheet = get(state);
    if (sheet.status !== "open" || sheet.readOnly || board === sheet.board) return;
    if (!run || run !== typed) past = [...past.slice(-99), sheet.board];
    typed = run;
    edit++;
    set({ board, copy: undefined });
    soon(run ? 500 : 0);
  }

  function undo() {
    const board = past.pop();
    if (!board) return;
    typed = undefined;
    edit++;
    set({ board });
    soon(0);
  }

  /** Writes what is waiting. False when it could not be written. */
  async function flush() {
    clearTimeout(timer);
    await saving;
    if (dirty()) await send();
    return !dirty();
  }

  /** Writes `text` beside the canvas under a name nothing has. */
  async function copy(text: string) {
    const [, stem, extension] = /^(.*?)(\.canvas)?$/is.exec(path)!;
    for (let number = 1; ; number++) {
      const name = `${stem} (copy${number > 1 ? ` ${number}` : ""})${extension ?? ".canvas"}`;
      try {
        const made = await engine.call("create_canvas", { path: name });
        await engine.call("save_canvas", { path: name, text, baseVersion: made.version });
        return name;
      } catch (error) {
        if ((error as EngineError).kind !== "already_exists" || number === 100) throw error;
      }
    }
  }

  /** The board here is written; what the file holds is kept in a copy first. */
  async function keepMine() {
    await saving;
    try {
      let kept: string | undefined;
      try {
        const disk = await read();
        kept = await copy(disk.text);
        version = disk.version;
      } catch (error) {
        if ((error as EngineError).kind !== "not_found") throw error;
        version = (await engine.call("create_canvas", { path })).version;
      }
      edit++;
      set({ conflict: false, error: undefined, copy: kept });
      await send();
    } catch (error) {
      set({ saving: "failed", error: error as EngineError });
    }
  }

  /** The file is shown; the board here is kept in a copy first. */
  async function useTheirs() {
    await saving;
    try {
      const kept = await copy(boards.write(get(state).board));
      await load();
      set({ copy: kept });
    } catch (error) {
      set({ saving: "failed", error: error as EngineError });
    }
  }

  /** No change events for canvases: looked at again when the window is. */
  async function reread() {
    if (dirty() || saving || get(state).status === "loading") return;
    const before = edit;
    try {
      const disk = await read();
      if (edit !== before || (disk.version === version && get(state).status === "open")) return;
    } catch {
      if (edit !== before) return;
    }
    await load();
  }

  return {
    path,
    state: { subscribe: state.subscribe },
    /** Where the board was looked at from, kept while the tab is open. */
    view: undefined as { x: number; y: number; zoom: number } | undefined,
    dismiss: () => set({ copy: undefined }),
    load,
    change,
    undo,
    flush,
    keepMine,
    useTheirs,
    reread,
  };
}
