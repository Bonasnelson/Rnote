// Autosave and recovery text for the open notes. No DOM: only timers and the engine.
import type { EngineError } from "../../../contract/types/EngineError";
import type { Engine } from "../engine/engine";

/** The editor's document, turned into a string only when it is written. */
type Text = { toString(): string };
type Timer = ReturnType<typeof setTimeout>;

type Note = {
  /** The version on disk that the text is based on. */
  version: string;
  text: Text;
  /** Number of the last edit, and of the last one that is on disk. */
  edit: number;
  saved: number;
  error?: EngineError;
  saving?: Promise<void>;
  keeping?: boolean;
  idle?: Timer;
  max?: Timer;
  keep?: Timer;
};

export type SaveState = "saved" | "saving" | "failed";

// The engine compares these within one run of the app, so one count serves every note and folder.
let edits = 0;

const dirty = (note: Note) => note.edit > note.saved;
/** Changed or removed outside: writing again needs the person's answer first. */
const held = (note: Note) => note.error?.kind === "conflict" || note.error?.kind === "not_found";

export function createSaver(
  engine: Engine,
  { changed, composing = () => false }: { changed: () => void; composing?: () => boolean },
) {
  const notes = new Map<string, Note>();
  let closed = false;

  async function keep(path: string, note: Note) {
    clearTimeout(note.keep);
    note.keep = undefined;
    // One write at a time; the one under way looks again when it is done.
    if (closed || note.keeping || !dirty(note)) return;
    note.keeping = true;
    const { edit, version } = note;
    try {
      await engine.call("keep_unsaved", { path, text: note.text.toString(), baseVersion: version, edit });
    } catch (error) {
      console.warn(error);
    }
    note.keeping = false;
    if (note.edit > edit) keepSoon(path, note);
  }

  function keepSoon(path: string, note: Note) {
    if (!closed) note.keep ??= setTimeout(() => void keep(path, note), 300);
  }

  async function write(path: string, note: Note) {
    clearTimeout(note.idle);
    clearTimeout(note.max);
    note.max = undefined;
    const { edit, version } = note;
    try {
      const done = await engine.call("save_note", { path, text: note.text.toString(), baseVersion: version, edit });
      Object.assign(note, { version: done.version, saved: edit, error: undefined });
    } catch (thrown) {
      const error = thrown as EngineError;
      // Here the text did reach the file, and the other program's is beside it.
      if (error.kind === "conflict" && error.theirCopy) {
        Object.assign(note, { version: error.version, saved: edit, error: undefined });
      } else {
        note.error = error;
        void keep(path, note);
      }
    }
    changed();
  }

  /** One save in flight: whoever asks meanwhile waits for the same one. */
  function send(path: string, note: Note) {
    return (note.saving ??= write(path, note).finally(() => (note.saving = undefined)));
  }

  /** A timer ran out. */
  async function due(path: string, note: Note) {
    if (closed) return;
    // Text still being composed by an input method is not written.
    if (composing()) {
      clearTimeout(note.idle);
      note.idle = setTimeout(() => void due(path, note), 200);
      return;
    }
    await note.saving;
    if (!closed && dirty(note) && !held(note)) await send(path, note);
  }

  /** Saves now. True when nothing of this note is left unsaved. */
  async function save(path: string) {
    const note = notes.get(path);
    if (!note) return true;
    while (!closed && dirty(note) && !held(note)) {
      await send(path, note);
      if (note.error) break;
    }
    return !dirty(note);
  }

  return {
    save,
    async saveAll() {
      const done = await Promise.all([...notes.keys()].map(save));
      return done.every(Boolean);
    },
    /** A note was read. Unsaved text of it keeps the version it is based on. */
    opened(path: string, version: string) {
      const note = notes.get(path);
      if (!note || !dirty(note)) notes.set(path, { version, text: "", edit: 0, saved: 0 });
    },
    edited(path: string, text: Text) {
      const note = notes.get(path);
      if (!note || closed) return;
      note.text = text;
      note.edit = ++edits;
      clearTimeout(note.idle);
      note.idle = setTimeout(() => void due(path, note), 1000);
      note.max ??= setTimeout(() => void due(path, note), 10000);
      keepSoon(path, note);
      changed();
    },
    /** For a tab that was closed, once its text is saved. */
    forget(path: string) {
      const note = notes.get(path);
      if (note && !dirty(note)) notes.delete(path);
    },
    state(path: string): SaveState {
      const note = notes.get(path);
      if (!note || !dirty(note)) return "saved";
      return note.error ? "failed" : "saving";
    },
    /** Notes whose text could not be written. */
    failed: () => new Set([...notes].filter(([, note]) => note.error && dirty(note)).map(([path]) => path)),
    /** Stops every timer. A later write could land in another folder's note of the same name. */
    close() {
      closed = true;
      for (const note of notes.values()) for (const timer of [note.idle, note.max, note.keep]) clearTimeout(timer);
    },
  };
}
