// Autosave and recovery text for the open notes. No DOM: only timers and the engine.
import type { EngineError } from "../../../contract/types/EngineError";
import type { Note as Disk } from "../../../contract/types/Note";
import type { Recovered } from "../../../contract/types/Recovered";
import type { Engine } from "../engine/engine";

/** The editor's document, turned into a string only when it is written. */
type Text = { toString(): string };
type Timer = ReturnType<typeof setTimeout>;

/** What a bar above the note has to say. */
type Notice =
  | { kind: "reloaded" }
  | { kind: "their_copy"; copy: string }
  | { kind: "read_only"; why: "encoding" | "attribute" };
export type Problem =
  | { kind: "failed"; error: EngineError }
  | { kind: "copy_failed"; error: EngineError }
  | { kind: "removed" | "changed" | "restored" }
  | Notice;

/** Why a note's tab cannot be closed without asking. */
export type Stuck = { kind: "gone" | "unsaved"; error?: EngineError; outside?: boolean };

type Note = {
  /** The version on disk that the text is based on. */
  version: string;
  text: Text;
  /** Number of the last edit, and of the last one that is on disk. */
  edit: number;
  saved: number;
  /** Why the last write failed. */
  error?: EngineError;
  copyError?: EngineError;
  /** Another program changed or removed the file: writing again needs the person's answer first. */
  outside?: "changed" | "removed";
  /** The version on disk that the person is being told about. */
  theirs?: string;
  /** Text from before a crash, not written until the person chooses it. */
  restored?: boolean;
  /** Something to tell that needs no decision. */
  notice?: Notice;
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
const held = (note: Note) => !!(note.outside || note.restored);
/** Text that is nowhere on disk and will not get there by itself. */
const stuck = (note: Note) => note.outside === "removed" || (dirty(note) && (!!note.error || held(note)));
const calm = { error: undefined, copyError: undefined, outside: undefined, theirs: undefined, restored: false };

export function createSaver(
  engine: Engine,
  {
    changed,
    composing = () => false,
    reloaded = () => {},
    written = () => {},
  }: {
    changed: () => void;
    composing?: () => boolean;
    /** Another program changed a note with no unsaved edits: show what is on disk now. */
    reloaded?: (path: string, note: Disk) => void;
    /** A note's file was written, which the engine reports to nobody. */
    written?: () => void;
  },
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
      Object.assign(note, { version: done.version, saved: edit, error: undefined, copyError: undefined });
      written();
    } catch (thrown) {
      const error = thrown as EngineError;
      // Here the text did reach the file, and the other program's is beside it.
      if (error.kind === "conflict" && error.theirCopy) {
        const notice = { kind: "their_copy", copy: error.theirCopy } as const;
        Object.assign(note, { version: error.version, saved: edit, error: undefined, notice });
        written();
      } else {
        if (error.kind === "conflict") Object.assign(note, { outside: "changed", theirs: error.version });
        else if (error.kind === "not_found") note.outside = "removed";
        else note.error = error;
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
      // On `max`, not `idle`: the next keystroke replaces `idle`, and a spent `max` is never set again.
      clearTimeout(note.max);
      note.max = setTimeout(() => void due(path, note), 200);
      return;
    }
    await note.saving;
    if (!closed && dirty(note) && !held(note)) await send(path, note);
  }

  function stopTimers(note: Note) {
    for (const timer of [note.idle, note.max, note.keep]) clearTimeout(timer);
    note.idle = note.max = note.keep = undefined;
  }

  function schedule(path: string, note: Note) {
    clearTimeout(note.idle);
    note.idle = setTimeout(() => void due(path, note), 1000);
    note.max ??= setTimeout(() => void due(path, note), 10000);
    keepSoon(path, note);
  }

  /** The text on screen is now what is on disk. */
  function settled(note: Note, disk: Disk) {
    stopTimers(note);
    Object.assign(note, calm, { version: disk.version, text: disk.text, saved: note.edit, notice: undefined });
  }

  /** Another program wrote the file, or removed it. */
  async function outside(path: string, version?: string) {
    const note = notes.get(path);
    if (!note) return;
    await note.saving;
    const gone = () => closed || notes.get(path) !== note;
    if (gone()) return;
    if (version === undefined) {
      Object.assign(note, { outside: "removed", theirs: undefined, notice: undefined });
      void keep(path, note);
    } else if (version === note.version) {
      if (note.outside !== "removed") return;
      note.outside = undefined;
      if (dirty(note)) schedule(path, note);
    } else if (dirty(note) || note.restored) {
      Object.assign(note, { outside: "changed", theirs: version });
    } else {
      try {
        const disk = await engine.call("read_note", { path });
        if (gone()) return;
        if (dirty(note)) Object.assign(note, { outside: "changed", theirs: disk.version });
        else {
          settled(note, disk);
          note.notice = { kind: "reloaded" };
          reloaded(path, disk);
        }
      } catch (error) {
        if ((error as EngineError).kind === "not_found") note.outside = "removed";
        else note.error = error as EngineError;
      }
    }
    changed();
  }

  const stop = [
    engine.on("note_changed", ({ path, version }) => void outside(path, version)),
    engine.on("note_removed", ({ path }) => void outside(path)),
  ];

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
    opened({ path, version, text, readOnly }: Disk) {
      const note = notes.get(path);
      if (note && (dirty(note) || held(note))) return;
      const notice = readOnly ? ({ kind: "read_only", why: readOnly } as const) : undefined;
      notes.set(path, { version, text, edit: 0, saved: 0, notice });
    },
    /** A recovery copy from before a crash, and the note on disk if there still is one. */
    restore(copy: Recovered, disk?: Disk) {
      if (disk && disk.text === copy.text) {
        return void engine.call("discard_recovery", { path: copy.path }).catch((error) => console.warn(error));
      }
      const note: Note = { version: copy.baseVersion, text: copy.text, edit: ++edits, saved: 0 };
      if (!disk) note.outside = "removed";
      else if (disk.version !== copy.baseVersion) Object.assign(note, { outside: "changed", theirs: disk.version });
      // Unchanged since the copy was kept, so this is the version a write replaces.
      else note.restored = true;
      notes.set(copy.path, note);
      changed();
    },
    edited(path: string, text: Text) {
      const note = notes.get(path);
      if (!note || closed) return;
      note.text = text;
      note.edit = ++edits;
      schedule(path, note);
      changed();
    },
    /** "Keep mine" and "Keep restored": the person was told it replaces the file. */
    async keepMine(path: string) {
      const note = notes.get(path);
      if (!note) return false;
      Object.assign(note, calm, { version: note.theirs ?? note.version, edit: ++edits });
      changed();
      return save(path);
    },
    /** "Use theirs" and "Use saved file". `put` replaces the editor's text so that undo brings it back. */
    async useTheirs(path: string, put: (text: string) => void) {
      const note = notes.get(path);
      if (!note) return;
      await note.saving;
      try {
        const disk = await engine.call("read_note", { path });
        put(disk.text);
        settled(note, disk);
        await engine.call("discard_recovery", { path });
      } catch (error) {
        if ((error as EngineError).kind === "not_found") note.outside = "removed";
        else note.error = error as EngineError;
      }
      changed();
    },
    /** Writes the text beside the note. The new path, where the note now is, or null if that failed. */
    async saveCopy(path: string) {
      const note = notes.get(path);
      if (!note) return null;
      await note.saving;
      const { edit } = note;
      let done;
      try {
        done = await engine.call("save_copy", { path, text: note.text.toString() });
      } catch (error) {
        note.copyError = error as EngineError;
        void keep(path, note);
        changed();
        return null;
      }
      stopTimers(note);
      notes.delete(path);
      Object.assign(note, calm, { version: done.version, saved: edit, notice: undefined });
      notes.set(done.path, note);
      // Typed while the copy was written.
      if (dirty(note)) schedule(done.path, note);
      await engine.call("discard_recovery", { path }).catch((error) => console.warn(error));
      changed();
      return done.path;
    },
    /** "Save again", for a note that another program moved or deleted. */
    async saveAgain(path: string) {
      const note = notes.get(path);
      if (!note) return;
      await note.saving;
      const { edit } = note;
      try {
        const done = await engine.call("create_note", { path, text: note.text.toString() });
        Object.assign(note, calm, { version: done.version, saved: edit });
        written();
        if (dirty(note)) schedule(path, note);
        await engine.call("discard_recovery", { path });
      } catch (thrown) {
        const error = thrown as EngineError;
        if (error.kind !== "already_exists") note.error = error;
        else {
          // A file is there again, so this is a change made outside.
          const disk = await engine.call("read_note", { path });
          Object.assign(note, { outside: "changed", theirs: disk.version, edit: ++edits });
        }
      }
      changed();
    },
    /** "Keep for later": true once a recovery copy of the text is written. */
    async keepForLater(path: string) {
      const note = notes.get(path);
      if (!note) return true;
      // A new number, or the engine would take this for a copy it already has.
      note.edit = ++edits;
      try {
        await engine.call("keep_unsaved", { path, text: note.text.toString(), baseVersion: note.version, edit: note.edit });
        return true;
      } catch (error) {
        console.warn(error);
        return false;
      }
    },
    /** "Discard text". */
    async discard(path: string) {
      const note = notes.get(path);
      if (note) stopTimers(note);
      // If this fails the copy comes back at the next start, which loses nothing.
      await engine.call("discard_recovery", { path }).catch((error) => console.warn(error));
    },
    /** Saves, and says why the note cannot be closed, or null if it can. */
    async settle(path: string): Promise<Stuck | null> {
      await save(path);
      const note = notes.get(path);
      if (!note || !stuck(note)) return null;
      const error = note.copyError ?? note.error;
      return { kind: note.outside === "removed" ? "gone" : "unsaved", error, outside: note.outside === "changed" };
    },
    /** For a tab that was closed: its text is on disk, kept for later or discarded. */
    drop(path: string) {
      const note = notes.get(path);
      if (note) stopTimers(note);
      notes.delete(path);
    },
    text: (path: string) => notes.get(path)?.text.toString() ?? "",
    problem(path: string): Problem | undefined {
      const note = notes.get(path);
      if (!note) return;
      if (note.copyError) return { kind: "copy_failed", error: note.copyError };
      if (note.outside) return { kind: note.outside };
      if (note.restored) return { kind: "restored" };
      if (note.error && dirty(note)) return { kind: "failed", error: note.error };
      return note.notice;
    },
    /** Takes down a notice. */
    dismiss(path: string) {
      const note = notes.get(path);
      if (note) note.notice = undefined;
      changed();
    },
    state(path: string): SaveState {
      const note = notes.get(path);
      if (!note || (!dirty(note) && note.outside !== "removed")) return "saved";
      return stuck(note) ? "failed" : "saving";
    },
    /** Notes whose text could not be written. */
    failed: () => new Set([...notes].filter(([, note]) => stuck(note)).map(([path]) => path)),
    /** Stops every timer. A later write could land in another folder's note of the same name. */
    close() {
      closed = true;
      stop.forEach((off) => off());
      for (const note of notes.values()) stopTimers(note);
    },
  };
}
