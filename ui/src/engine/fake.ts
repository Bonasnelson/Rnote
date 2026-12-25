// An in-memory engine for building the interface. Behaves as contract/scenarios describes,
// and has switches to force every error and event.
import type { Counted } from "../../../contract/types/Counted";
import type { EngineError } from "../../../contract/types/EngineError";
import type { Events } from "../../../contract/types/Events";
import type { IndexState } from "../../../contract/types/IndexState";
import type { NameError } from "../../../contract/types/NameError";
import type { Results } from "../../../contract/types/Results";
import type { Args, Command, Engine } from "./engine";
import { databaseCalls } from "./fakeData";
import { findLinks, nameKey, resolveLink } from "./links";
import { searchLines } from "./search";
import { logCalls } from "./fakeLogs";
import { taskCalls } from "./fakeTasks";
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

const frontMatter = /^---\r?\n[\s\S]*?\r?\n(---|\.\.\.)\r?(\n|$)/;

/** A rough version of the engine's card text, enough for the interface. */
function excerptOf(text: string, path: string): string {
  const name = path.split("/").pop()!.slice(0, -3).toLowerCase();
  let body = text.replace(frontMatter, "").trimStart();
  // The card shows the name above, so a title that repeats it is left out.
  const title = body.match(/^#+[ \t]+(.*)/);
  if (title && title[1]!.trim().toLowerCase() === name) body = body.slice(title[0].length);
  body = body.replace(/^[ \t]*\|.*$/gm, "");
  const plain = body.replace(/^\s*(#+|>|[-*+]|\d+[.)])[ \t]+(\[[ xX]\][ \t]+)?/gm, "").replace(/\*\*|__|~~|`|\[\[|\]\]/g, "").replace(/(?<![\p{L}\p{N}])([*_])(?=[^\s*_])(.*?[^\s*_])\1(?![\p{L}\p{N}])/gu, "$2");
  return [...plain.replace(/\s+/g, " ").trim()].slice(0, 160).join("");
}

const escaped = (text: string) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** The type of a pasted picture by its first bytes, as crates/engine/src/image.rs tells it. */
function pictureKind(data: string): string {
  let bytes = "";
  try {
    bytes = atob(data);
  } catch {
    reject({ kind: "other", message: "The pasted picture could not be read." });
  }
  if (bytes.startsWith("\x89PNG\r\n\x1a\n")) return "png";
  if (bytes.startsWith("\xff\xd8\xff")) return "jpg";
  if (/^GIF8[79]a/.test(bytes)) return "gif";
  if (bytes.startsWith("RIFF") && bytes.slice(8, 12) === "WEBP") return "webp";
  return reject({ kind: "other", message: "Only PNG, JPEG, GIF and WebP can be pasted." });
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
  // The fake calls no model: it answers from the files it holds.
  const ai = { provider: "off" as "off" | "local" | "cloud", localModel: "", cloudModel: "", hasKey: false };
  let hasCalendar = false;
  let reminding = { on: false, time: "09:00" };
  const aiOn = () => {
    const off = (message: string) => reject({ kind: "other", message });
    if (ai.provider === "off") off("AI is turned off. Turn it on in the AI settings.");
    if (ai.provider === "cloud" && !ai.hasKey) off("Add your Claude API key in the AI settings.");
  };
  // Earlier texts of each note, oldest first; the id is when it was kept.
  const kept = new Map<string, { id: number; text: string }[]>();
  const boards = new Map<string, string>(); // canvases
  const keepCopy = (path: string, text: string) => {
    const copies = kept.get(path) ?? [];
    const newest = copies.at(-1);
    if (newest?.text === text) return;
    copies.push({ id: Math.max(Date.now(), (newest?.id ?? 0) + 1), text });
    kept.set(path, copies.slice(-50));
  };
  // Files outside the folder that the user chose, by full path; null once gone.
  const outside = new Map<string, string | null>();
  const outsideRecovery = new Map<string, Recovery>();
  const dialog: { open_file: Results["open_file"] } = { open_file: null };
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
  const same = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

  const chosen = (path: string) => [...outside.keys()].find((p) => same(p, path)) ?? reject({ kind: "outside_folder" });

  function keep(into: Map<string, Recovery>, key: string, { text, baseVersion, edit }: Omit<Recovery, "path">) {
    if ((into.get(key)?.edit ?? -1) < edit) into.set(key, { path: key, text, baseVersion, edit });
    return null;
  }

  /** Every link between two notes and the places they name, each by its lowercased path. */
  function linked() {
    const all = notes();
    const places = new Map<string, { path: string; missing: boolean }>();
    const links = new Map<string, [string, string]>();
    for (const from of all)
      for (const { target } of findLinks(files.get(from)!)) {
        const to = resolveLink(all, from, target);
        const [near, far] = [from.toLowerCase(), to.path.toLowerCase()];
        if (to.status === "attachment" || near === far) continue;
        places.set(near, { path: from, missing: false });
        if (!places.has(far)) places.set(far, { path: to.path, missing: to.status === "missing" });
        links.set(JSON.stringify([near, far]), [near, far]);
      }
    return { places, links };
  }

  /** The places with a step, and the links among them, in the engine's order. */
  function drawn({ places, links }: ReturnType<typeof linked>, steps: Map<string, number>) {
    const nodes = [...steps].map(([key, step]) => {
      const place = places.get(key)!;
      return { path: place.path, name: place.path.split("/").pop()!.slice(0, -3), step, missing: place.missing };
    });
    nodes.sort((a, b) => a.step - b.step || byName(a.name, b.name) || byName(a.path, b.path));
    const edges = [...links.values()]
      .filter(([from, to]) => steps.has(from) && steps.has(to))
      .sort(([a, b], [c, d]) => (a === c ? (b < d ? -1 : 1) : a < c ? -1 : 1))
      .map(([from, to]) => ({ from: places.get(from)!.path, to: places.get(to)!.path }));
    return { nodes, edges };
  }

  // shortcut: headings, paragraphs and wiki links only, and the rest is shown as written.
  // Add more when a screen built on the fake needs it; crates/engine/src/render.rs is the real one.
  function rendered(path: string, text: string) {
    const inline = (line: string) =>
      line
        .split(/\[\[([^[\]|\n]+)(?:\|([^[\]\n]*))?\]\]/)
        .map((part, i, parts) => {
          if (i % 3 === 0) return escaped(part);
          if (i % 3 === 2) return "";
          const to = resolveLink(notes(), path, part.trim());
          const heading = to.heading === null ? "" : ` data-heading="${escaped(to.heading)}"`;
          return `<a class="wiki" href="#" data-target="${escaped(to.target)}" data-status="${to.status}" data-path="${escaped(to.path)}"${heading}>${escaped(parts[i + 1] ?? part)}</a>`;
        })
        .join("");
    return text
      .replace(frontMatter, "")
      .split(/\n\s*\n/)
      .map((block) => block.trim())
      .filter(Boolean)
      .map((block) => {
        const heading = block.match(/^(#{1,6}) (.*)$/);
        return heading ? `<h${heading[1]!.length}>${inline(heading[2]!)}</h${heading[1]!.length}>\n` : `<p>${inline(block)}</p>\n`;
      })
      .join("");
  }

  /** The note and where a rename would put it, refused as the engine refuses it. */
  function renaming(path: string, newPath: string): [string, string] {
    const from = existing(path);
    const parts = newPath.split("/");
    const name = parts.pop()!;
    const reason = nameError(name);
    if (reason) reject({ kind: "invalid_name", reason });
    const own = from.split("/").slice(0, -1).join("/");
    if (!same(parts.join("/"), own)) reject({ kind: "other", message: "a rename keeps the note in its folder" });
    const to = own ? `${own}/${name}` : name;
    if (!same(from, to) && find(to) !== undefined) reject({ kind: "already_exists" });
    return [from, to];
  }

  /** `text` with each link leading where it did, as crates/engine/src/rename.rs writes it. */
  function relinked(note: string, text: string, from: string, to: string) {
    const others = notes().filter((path) => !same(path, from) && !same(path, to));
    const [before, after] = [[...others, from], [...others, to]];
    const [wasAt, isAt] = same(note, from) || same(note, to) ? [from, to] : [note, note];
    const lines = text.split("\n");
    // From the end, so that the places of the links before stay right.
    for (const { target, at } of findLinks(text).reverse()) {
      const written = target.split("#")[0]!.trimEnd();
      const was = resolveLink(before, wasAt, written);
      if (!written || was.status !== "found") continue;
      const moved = same(was.path, from);
      const meant = moved ? to : was.path;
      if (!moved && same(resolveLink(after, isAt, written).path, meant)) continue;
      const stem = meant.slice(0, -3);
      const name = stem.split("/").pop()!;
      const short = !written.includes("/") && same(resolveLink(after, isAt, name).path, meant);
      const next = (short ? name : stem.includes("/") ? stem : `/${stem}`) + (written.match(/\.md$/i)?.[0] ?? "");
      const line = lines[at.line - 1]!;
      const start = line.indexOf(written, at.start + 2);
      lines[at.line - 1] = line.slice(0, start) + next + line.slice(start + written.length);
    }
    return lines.join("\n");
  }

  const linking = (from: string, to: string) =>
    counted(() => (from === to ? [] : notes().sort(byName).filter((path) => relinked(path, files.get(path)!, from, to) !== files.get(path))));
  /** The last rename asked about: what each of its notes held then. */
  let previewed: { from: string; to: string; versions: Map<string, string> } | null = null;

  const handlers: Handlers = {
    ...taskCalls({
      paths: () => notes().sort(byName),
      read: (path) => handlers.read_note!({ path }),
      save: (path, text, baseVersion) => void handlers.save_note!({ path, text, baseVersion, edit: 0 }),
      counted,
      reject,
    }),
    ...logCalls({
      paths: notes,
      read: (path) => handlers.read_note!({ path }),
      create: (path, text) => void add(path, text),
      save: (path, text, baseVersion) => void handlers.save_note!({ path, text, baseVersion, edit: 0 }),
      reject,
    }),
    ...databaseCalls({
      paths: notes,
      text: (path) => files.get(path)!,
      read: (path) => handlers.read_note!({ path }),
      create: (path, text) => add(path, text),
      save: (path, text, baseVersion) => void handlers.save_note!({ path, text, baseVersion, edit: 0 }),
      counted,
      version: versionOf,
    }),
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
        return found === undefined ? "" : excerptOf(files.get(found)!, found);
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
      const old = files.get(found)!;
      const newest = kept.get(found)?.at(-1)?.id;
      // At most one copy in five minutes, unless the text is halved.
      if (old !== text && (newest === undefined || Date.now() - newest >= 300_000 || text.length * 2 < old.length))
        keepCopy(found, old);
      put(found, text);
      // The app's own change is not one a rename has to step round.
      if (previewed?.versions.get(found) === baseVersion) previewed.versions.set(found, versionOf(text));
      if ((recovery.get(found)?.edit ?? Infinity) <= edit) recovery.delete(found);
      return { version: versionOf(text) };
    },
    create_note: ({ path, text }) => add(path, text ?? ""),
    // The fake downloads nothing: the note names the address it was given.
    clip_page: ({ url }) => {
      const host = /^https?:\/\/([^/?#:]+)/i.exec(url.trim())?.[1];
      if (!host) return reject({ kind: "other", message: "Only http and https addresses can be clipped." });
      let name = `${host}.md`;
      for (let n = 2; find(name) !== undefined; n++) name = `${host} ${n}.md`;
      return add(name, `---\nsource: '${url.trim()}'\n---\n\nClipped page.\n`);
    },
    calendar_link: ({ link }) => {
      const given = link.trim();
      if (given && !/^(https|webcal):\/\/\S+$/i.test(given))
        return reject({ kind: "other", message: "Paste the private calendar address. It starts with https:// or webcal://." });
      hasCalendar = given !== "";
      return { linked: hasCalendar, events: [], problem: null };
    },
    calendar_events: ({ from }) => ({
      linked: hasCalendar,
      events: hasCalendar
        ? [{ uid: "1", title: "Stand-up", start: `${from}T09:00`, end: `${from}T09:15`, location: "", attendees: ["Sam"] }]
        : [],
      problem: null,
    }),
    // The fake schedules nothing.
    reminders: () => ({ ...reminding, scheduled: 0, problem: null }),
    set_reminders: ({ on, time }) => {
      if (!/^([01]\d|2[0-3]):[0-5]\d$/.test(time))
        return reject({ kind: "other", message: "Give the time as hours and minutes, such as 09:00." });
      reminding = { on, time };
      return { ...reminding, scheduled: 0, problem: null };
    },
    ai_settings: () => ({ ...ai }),
    ai_configure: ({ provider, localModel, cloudModel, key }) => {
      Object.assign(ai, { provider, localModel, cloudModel });
      if (key !== null) ai.hasKey = key.trim() !== "";
      return { ...ai };
    },
    ai_models: () => ["llama3.2"],
    ai_edit: ({ action, text }) => {
      aiOn();
      return { text: action === "summarise" ? `Summary: ${text.trim().split("\n")[0]}` : text.trim() };
    },
    ai_suggest: ({ path, text }) => {
      aiOn();
      const lower = text.toLowerCase();
      const links = [...files.keys()]
        .filter((other) => other !== path && other.toLowerCase().endsWith(".md"))
        .map((other) => other.split("/").pop()!.slice(0, -3))
        .filter((name) => !lower.includes(`[[${name.toLowerCase()}`));
      return { links: links.slice(0, 5), tags: ["idea"] };
    },
    ai_ask: ({ question }) => {
      aiOn();
      const words = question.toLowerCase().split(/[^\p{L}\p{N}]+/u).filter((word) => word.length > 3);
      const sources = [...files]
        .filter(([path, text]) => path.endsWith(".md") && words.some((word) => text.toLowerCase().includes(word)))
        .map(([path]) => path)
        .slice(0, 8);
      if (sources.length === 0) return { answer: "No note uses the words of this question.", sources };
      return { answer: `From your notes: ${sources.map((path) => `[[${path.slice(0, -3)}]]`).join(", ")}`, sources };
    },
    // The fake opens no dialog and copies nothing.
    attach: ({ paths }) => (paths.length ? paths : ["file.pdf"]).map((path) => `attachments/${path.split(/[\\/]/).pop()}`),
    save_recording: ({ data }) => {
      if (!data) return reject({ kind: "other", message: "This is not a sound recording." });
      return `attachments/recording-${Date.now()}.weba`;
    },
    save_annotated: ({ path, data }) => {
      if (!data || !/\.pdf$/i.test(path)) return reject({ kind: "other", message: "This is not a PDF." });
      return path.replace(/(-annotated)?\.pdf$/i, "-annotated.pdf");
    },
    // The fake has no scanner: one page each time.
    scan: () => [`attachments/scan-${Date.now()}.jpg`],
    // The fake reads no files: one note with a made-up name each time.
    import_email: () => [`Email ${Date.now()}.md`],
    save_drawing: () => `attachments/drawing-${Date.now()}.svg`,
    // The fake cannot read writing: always the same words.
    read_handwriting: () => "handwritten words",
    save_copy: ({ path, text }) => {
      const stem = inside(path).replace(/\.md$/i, "");
      let n = 1;
      const name = () => `${stem} (my copy${n > 1 ? ` ${n}` : ""}).md`;
      while (find(name()) !== undefined) n++;
      return add(name(), text);
    },
    keep_unsaved: ({ path, text, baseVersion, edit }) => keep(recovery, find(path) ?? path, { text, baseVersion, edit }),
    history: ({ path }) =>
      (kept.get(find(path) ?? path) ?? [])
        .map(({ id, text }) => ({ id: String(id), keptAt: id, size: new TextEncoder().encode(text).length }))
        .reverse(),
    read_history: ({ path, id }) => {
      const found = kept.get(find(path) ?? path)?.find((copy) => String(copy.id) === id);
      return found ? { text: found.text } : reject({ kind: "not_found" });
    },
    keep_history: ({ path }) => {
      const found = existing(path);
      if (locked.has(found)) reject({ kind: "read_only" });
      keepCopy(found, files.get(found)!);
      return null;
    },
    canvases: () => [...boards.keys()].sort(),
    read_canvas: ({ path }) => {
      const text = boards.get(path) ?? reject({ kind: "not_found" });
      return { path, text, version: versionOf(text), readOnly: null };
    },
    create_canvas: ({ path }) => {
      if (boards.has(path)) reject({ kind: "already_exists" });
      const text = '{"nodes":[],"edges":[]}\n';
      boards.set(path, text);
      return { path, version: versionOf(text) };
    },
    save_canvas: ({ path, text, baseVersion }) => {
      const version = versionOf(boards.get(path) ?? reject({ kind: "not_found" }));
      if (version !== baseVersion) reject({ kind: "conflict", version, theirCopy: null });
      try {
        const board = JSON.parse(text);
        if (!board || Array.isArray(board) || typeof board !== "object") throw 0;
        if (["nodes", "edges"].some((key) => key in board && !Array.isArray(board[key]))) throw 0;
      } catch {
        reject({ kind: "other", message: "not a canvas, or over 5 MB" });
      }
      boards.set(path, text);
      return { version: versionOf(text) };
    },
    list_recovery: () => [...recovery.values()].map(({ path, text, baseVersion }) => ({ path, text, baseVersion })),
    discard_recovery: ({ path }) => {
      // A full path is a chosen file's.
      if (/^([a-z]:|\\\\)/i.test(path)) outsideRecovery.delete([...outsideRecovery.keys()].find((p) => same(p, path)) ?? path);
      else recovery.delete(find(path) ?? path);
      return null;
    },
    render: ({ path, text }) => rendered(path, text),
    export_html: ({ path }) => `C:\\Exports\\${inside(path).split("/").pop()!.replace(/\.md$/i, "")}.html`,
    save_image: ({ data }) => {
      const kind = pictureKind(data);
      const stem = `attachments/pasted-${Date.now()}`;
      let name = `${stem}.${kind}`;
      for (let n = 2; find(name) !== undefined; n++) name = `${stem}-${n}.${kind}`;
      put(name, atob(data));
      return name;
    },
    open_file: () => dialog.open_file,
    read_file: ({ path }) => {
      const key = chosen(path);
      const text = outside.get(key)!;
      const kept = outsideRecovery.get(key);
      if (text === null && !kept) reject({ kind: "not_found" });
      return {
        note: text === null ? null : { path: key, text, version: versionOf(text), readOnly: null },
        unsaved: kept ? { path: key, text: kept.text, baseVersion: kept.baseVersion } : null,
      };
    },
    save_file: ({ path, text, baseVersion, edit }) => {
      const key = chosen(path);
      const stored = outside.get(key)!;
      // No base version writes a file that is gone back, never over one.
      if (baseVersion === "") {
        if (stored !== null) reject({ kind: "already_exists" });
      } else if (stored === null) reject({ kind: "not_found" });
      else if (versionOf(stored) !== baseVersion) reject({ kind: "conflict", version: versionOf(stored), theirCopy: null });
      outside.set(key, text);
      if ((outsideRecovery.get(key)?.edit ?? Infinity) <= edit) outsideRecovery.delete(key);
      return { version: versionOf(text) };
    },
    keep_file_unsaved: ({ path, text, baseVersion, edit }) => keep(outsideRecovery, chosen(path), { text, baseVersion, edit }),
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
    graph: ({ path, depth }) =>
      counted(() => {
        const found = linked();
        const centre = path.toLowerCase();
        if (!found.places.has(centre)) found.places.set(centre, { path, missing: find(path) === undefined });
        const steps = new Map([[centre, 0]]);
        for (let step = 1; step <= Math.min(Math.max(depth, 1), 2); step++)
          for (const [from, to] of [...found.links.values()])
            for (const [near, far] of [[from, to], [to, from]] as const)
              if (steps.get(near) === step - 1 && !steps.has(far)) steps.set(far, step);
        return drawn(found, steps);
      }),
    full_graph: () =>
      counted(() => {
        const found = linked();
        for (const note of notes())
          if (!found.places.has(note.toLowerCase())) found.places.set(note.toLowerCase(), { path: note, missing: false });
        return drawn(found, new Map([...found.places.keys()].map((key) => [key, 0])));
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
    rename_preview: ({ path, newPath }) => {
      const [from, to] = renaming(path, newPath);
      const found = linking(from, to);
      if (found.state === "ready")
        previewed = { from, to, versions: new Map(found.value.map((note) => [note, versionOf(files.get(note)!)])) };
      return found;
    },
    rename_note: ({ path, newPath }) => {
      const [from, to] = renaming(path, newPath);
      if (from === to) return { path: to, updated: [], failed: [] };
      const found = linking(from, to);
      if (found.state !== "ready") return reject({ kind: "other", message: "links are still being counted" });
      const asked = previewed?.from === from && previewed.to === to ? previewed.versions : null;
      previewed = null;
      const done: Results["rename_note"] = { path: to, updated: [], failed: [] };
      const total = found.value.length;
      emit("rename_progress", { done: 0, total });
      if (from !== to) {
        files.set(to, files.get(from)!);
        times.set(to, times.get(from)!);
        files.delete(from);
        const copies = kept.get(from);
        if (copies) kept.set(to, copies);
        kept.delete(from);
        const reason = locked.get(from);
        if (reason) locked.set(to, reason);
      }
      found.value.forEach((counted, i) => {
        const note = counted === from ? to : counted;
        const text = files.get(note)!;
        const next = relinked(note, text, from, to);
        const version = versionOf(text);
        if (next !== text) {
          if (version !== (asked?.get(counted) ?? version))
            done.failed.push({ path: note, reason: { kind: "conflict", version, theirCopy: null } });
          else if (locked.has(note)) done.failed.push({ path: note, reason: { kind: "read_only" } });
          else {
            keepCopy(note, text);
            put(note, next);
            done.updated.push({ path: note, version: versionOf(next) });
          }
        }
        emit("rename_progress", { done: i + 1, total });
      });
      return done;
    },
    take_rename_report: () => null,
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
    /** The next "open file" dialog answers `path`, holding `text`. Again: another program wrote it, or removed it (null). */
    chooseFile(path: string, text: string | null) {
      outside.set([...outside.keys()].find((p) => same(p, path)) ?? path, text);
      dialog.open_file = { kind: "file", path };
    },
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
