// An in-memory engine for building the interface. Behaves as contract/scenarios describes,
// and has switches to force every error and event.
import type { Counted } from "../../../contract/types/Counted";
import type { EngineError } from "../../../contract/types/EngineError";
import type { Events } from "../../../contract/types/Events";
import type { IndexState } from "../../../contract/types/IndexState";
import type { NameError } from "../../../contract/types/NameError";
import type { Results } from "../../../contract/types/Results";
import type { Args, Command, Engine } from "./engine";
import { findLinks, nameKey, resolveLink } from "./links";
import { searchLines } from "./search";
import { readTags } from "./tags";

type Recovery = { path: string; text: string; baseVersion: string; edit: number };
type Handlers = { [C in Command]?: (args: Args<C>) => Results[C] };

/** Content hash, so the same text always has the same version. */
function versionOf(text: string): string {
  let hash = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  return (hash >>> 0).toString(16);
}

const reject = (error: EngineError): never => {
  throw error;
};

function nameError(name: string): NameError | null {
  const bad = name.match(/[\\/:*?"<>|#[\]^\u0000-\u001f]/);
  if (bad) return { kind: "character", character: bad[0] };
  const stem = name.replace(/\.md$/i, "");
  if (stem === "") return { kind: "empty" };
  if (/^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i.test(stem.split(".")[0]!)) return { kind: "reserved" };
  if (/[. ]$/.test(name) || /[. ]$/.test(stem)) return { kind: "trailing_dot_or_space" };
  if (name.length > 255) return { kind: "too_long" };
  return null;
}

/** A rough version of the engine's card text, enough for the interface. */
function excerptOf(text: string): string {
  const body = text.replace(/^---\r?\n[\s\S]*?\r?\n(---|\.\.\.)\r?(\n|$)/, "");
  const plain = body.replace(/^\s*(#+|>|[-*+]|\d+[.)])[ \t]+(\[[ xX]\][ \t]+)?/gm, "").replace(/\*\*|__|~~|`|\[\[|\]\]/g, "");
  return [...plain.replace(/\s+/g, " ").trim()].slice(0, 160).join("");
}

function inside(path: string): string {
  if (/^([a-z]:|[\\/])/i.test(path) || path.split(/[\\/]/).includes("..")) reject({ kind: "outside_folder" });
  return path;
}

export function createFake(initial: Record<string, string>, folder = "C:\\Notes") {
  const files = new Map(Object.entries(initial));
  // The first note was written now, each following one a day earlier.
  const times = new Map(Object.keys(initial).map((path, i) => [path, Date.now() - i * 86_400_000]));
  const put = (path: string, text: string) => {
    files.set(path, text);
    times.set(path, Date.now());
  };
  const recovery = new Map<string, Recovery>();
  const locked = new Map<string, "encoding" | "attribute">();
  const forced = new Map<Command, EngineError>();
  const listeners = new Map<keyof Events, Set<(payload: never) => void>>();
  const pending: Results["pending_recovery"] = [];

  /** The stored spelling of a path; Windows ignores case. */
  const find = (path: string) => {
    const wanted = inside(path).toLowerCase();
    return [...files.keys()].find((p) => p.toLowerCase() === wanted);
  };
  const existing = (path: string) => find(path) ?? reject({ kind: "not_found" });

  function add(path: string, text: string) {
    for (const part of inside(path).split("/")) {
      const reason = nameError(part);
      if (reason) reject({ kind: "invalid_name", reason });
    }
    if (find(path) !== undefined) reject({ kind: "already_exists" });
    put(path, text);
    return { path, version: versionOf(text) };
  }

  function emit<E extends keyof Events>(event: E, payload: Events[E]) {
    listeners.get(event)?.forEach((handler) => handler(payload as never));
  }

  let index: IndexState = { state: "ready", skipped: 0 };
  const setIndex = (state: IndexState) => {
    index = state;
    emit("index_progress", state);
  };
  const counted = <T>(value: () => T): Counted<T> => {
    if (index.state === "counting") return { state: "counting" };
    if (index.state === "failed") return { state: "failed", reason: index.reason };
    return { state: "ready", value: value() };
  };
  const notes = () => [...files.keys()].filter((path) => /\.md$/i.test(path));
  const byName = (a: string, b: string) => (a.toLowerCase() < b.toLowerCase() ? -1 : 1);

  const handlers: Handlers = {
    open_folder: ({ path }) =>
      path === folder
        ? (setIndex(index), { path: folder, name: folder.split("\\").pop()! })
        : reject({ kind: "folder_unavailable", message: `${path} is not there` }),
    list_entries: () => {
      const entries = new Map<string, "folder" | "note">();
      for (const path of files.keys()) {
        const parts = path.split("/");
        if (parts.some((p) => p.startsWith(".")) || !/\.md$/i.test(path)) continue;
        parts.slice(0, -1).forEach((_, i) => entries.set(parts.slice(0, i + 1).join("/"), "folder"));
        entries.set(path, "note");
      }
      return [...entries].sort(([a], [b]) => (a < b ? -1 : 1)).map(([path, kind]) => (kind === "note" ? { path, kind, modified: times.get(path)! } : { path, kind }));
    },
    excerpts: ({ paths }) =>
      paths.map((path) => {
        const found = find(path);
        return found === undefined ? "" : excerptOf(files.get(found)!);
      }),
    rescan: () => null,
    pending_recovery: () => pending,
    read_note: ({ path }) => {
      const found = existing(path);
      const text = files.get(found)!;
      return { path: found, text, version: versionOf(text), readOnly: locked.get(found) ?? null };
    },
    save_note: ({ path, text, baseVersion, edit }) => {
      const found = existing(path);
      if (locked.has(found)) reject({ kind: "read_only" });
      const version = versionOf(files.get(found)!);
      if (version !== baseVersion) reject({ kind: "conflict", version, theirCopy: null });
      put(found, text);
      if ((recovery.get(found)?.edit ?? Infinity) <= edit) recovery.delete(found);
      return { version: versionOf(text) };
    },
    create_note: ({ path, text }) => add(path, text ?? ""),
    save_copy: ({ path, text }) => {
      const stem = inside(path).replace(/\.md$/i, "");
      let n = 1;
      const name = () => `${stem} (my copy${n > 1 ? ` ${n}` : ""}).md`;
      while (find(name()) !== undefined) n++;
      return add(name(), text);
    },
    keep_unsaved: ({ path, text, baseVersion, edit }) => {
      const key = find(path) ?? path;
      if ((recovery.get(key)?.edit ?? -1) < edit) recovery.set(key, { path: key, text, baseVersion, edit });
      return null;
    },
    list_recovery: () => [...recovery.values()].map(({ path, text, baseVersion }) => ({ path, text, baseVersion })),
    discard_recovery: ({ path }) => {
      recovery.delete(find(path) ?? path);
      return null;
    },
    note_names: () => notes().map((path) => ({ path, name: path.split("/").pop()!.slice(0, -3) })),
    note_tags: () =>
      counted(() =>
        notes()
          .sort(byName)
          .flatMap((path) => {
            const { tags } = readTags(files.get(path)!);
            return tags.length ? [{ path, tags }] : [];
          }),
      ),
    resolve_links: ({ from, targets }) => counted(() => targets.map((target) => resolveLink(notes(), from, target))),
    backlinks: ({ path }) =>
      counted(() => {
        const wanted = path.toLowerCase();
        const all = notes();
        return all
          .filter((from) => from.toLowerCase() !== wanted)
          .sort(byName)
          .flatMap((from) =>
            findLinks(files.get(from)!)
              .filter(({ target }) => nameKey(target) === nameKey(path) && resolveLink(all, from, target).path.toLowerCase() === wanted)
              .map(({ at }) => ({ path: from, at })),
          );
      }),
    outgoing_links: ({ path }) =>
      counted(() => {
        const found = find(path);
        const seen = new Set([path.toLowerCase()]);
        return findLinks(found === undefined ? "" : files.get(found)!)
          .map(({ target }) => resolveLink(notes(), path, target))
          .filter((to) => !seen.has(to.path.toLowerCase()) && !!seen.add(to.path.toLowerCase()));
      }),
    delete_preview: ({ path }) => {
      const links = handlers.backlinks!({ path });
      return links.state === "ready" ? { state: "ready", value: [...new Set(links.value.map((link) => link.path))] } : links;
    },
    delete_note: ({ path }) => {
      const found = existing(path);
      files.delete(found);
      recovery.delete(found);
      return null;
    },
    search: ({ query, limit }) => {
      if (index.state === "failed") reject({ kind: "other", message: index.reason });
      const found = notes()
        .sort(byName)
        .flatMap((path) => {
          const lines = searchLines(files.get(path)!, query);
          return lines ? [{ path, lines }] : [];
        });
      return { notes: found.slice(0, limit), more: found.length > limit, incomplete: index.state === "counting" };
    },
    index_state: () => index,
    rebuild_index: () => {
      setIndex({ state: "counting", done: 0, total: notes().length });
      setTimeout(() => setIndex({ state: "ready", skipped: 0 }));
      return null;
    },
  };

  const engine: Engine = {
    async call(command, args) {
      const error = forced.get(command);
      if (error) throw error;
      // Commands of later phases answer like the real engine's stubs.
      const handler = handlers[command] as ((a: typeof args) => Results[typeof command]) | undefined;
      return handler ? handler(args) : reject({ kind: "not_available_yet" });
    },
    on(event, handler) {
      const set = listeners.get(event) ?? new Set();
      listeners.set(event, set.add(handler as (payload: never) => void));
      return () => void set.delete(handler as (payload: never) => void);
    },
  };

  return {
    ...engine,
    folder,
    emit,
    /** Every later `command` rejects with `error` until it is set to null. */
    fail(command: Command, error: EngineError | null) {
      if (error) forced.set(command, error);
      else forced.delete(command);
    },
    readOnly(path: string, reason: "encoding" | "attribute") {
      locked.set(existing(path), reason);
    },
    /** Puts the index in one state, to see what is shown meanwhile. */
    indexAs: setIndex,
    pendingRecovery(found: Results["pending_recovery"]) {
      pending.splice(0, pending.length, ...found);
    },
    /** Another program writes a file. */
    write(path: string, text: string) {
      const found = find(path);
      put(found ?? path, text);
      emit("index_progress", index);
      emit("note_changed", { path: found ?? path, version: versionOf(text) });
      if (found === undefined) emit("list_changed", null);
    },
    /** Another program deletes a file. */
    remove(path: string) {
      const found = existing(path);
      files.delete(found);
      emit("index_progress", index);
      emit("note_removed", { path: found });
      emit("list_changed", null);
    },
  };
}
