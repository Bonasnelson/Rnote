// Adding and removing a tag as an edit of the front matter: only the `tags` entry changes.
import { isolateHistory } from "@codemirror/commands";
import type { ChangeSpec, EditorState, TransactionSpec } from "@codemirror/state";
import { isName, parseTags } from "../engine/tags";

export function nameError(name: string): string | null {
  if (!name) return "Give the tag a name.";
  if (/\s/.test(name)) return "A tag name cannot have spaces.";
  if (/^\p{N}+$/u.test(name)) return "A tag name cannot be only digits.";
  return isName(name) ? null : "A tag name can use letters, digits, - _ and /.";
}

/** Quoted where YAML would not take the bare name for text. */
const written = (name: string) => (/^(-|\p{N}|(true|false|null|yes|no|on|off)$)/iu.test(name) ? `"${name}"` : name);

function edit(state: EditorState, spec: ChangeSpec): TransactionSpec {
  const changes = state.changes(spec);
  return {
    changes,
    // After what is put in, so that a caret at the start stays out of new front matter.
    selection: state.selection.map(changes, 1),
    annotations: isolateHistory.of("full"),
    userEvent: "input.tags",
  };
}

export function addTag(state: EditorState, name: string): TransactionSpec | null {
  if (state.readOnly || !isName(name)) return null;
  const text = state.doc.toString();
  const parsed = parseTags(text);
  if (!parsed || parsed.tags.some((tag) => tag.toLowerCase() === name.toLowerCase())) return null;
  const { close, entry } = parsed;
  const item = written(name);
  if (close < 0) return edit(state, { from: 0, insert: `---\ntags: [${item}]\n---\n` });
  if (!entry) return edit(state, { from: close, insert: `tags: [${item}]\n` });
  if (entry.items.length === 0) return edit(state, { from: entry.from + 5, to: entry.to, insert: ` [${item}]` });
  if (entry.form === "block") return edit(state, { from: entry.to, insert: `\n${entry.indent}- ${item}` });
  if (entry.form === "flow") return edit(state, { from: entry.valueTo - 1, insert: `, ${item}` });
  const old = text.slice(entry.valueFrom, entry.valueTo);
  return edit(state, { from: entry.valueFrom, to: entry.valueTo, insert: `[${old}, ${item}]` });
}

export function removeTag(state: EditorState, name: string): TransactionSpec | null {
  if (state.readOnly) return null;
  const text = state.doc.toString();
  const parsed = parseTags(text);
  if (!parsed?.entry) return null;
  const { close, end, entry } = parsed;
  const gone = (item: { name: string }) => item.name.toLowerCase() === name.toLowerCase();
  const kept = entry.items.filter((item) => !gone(item));
  if (kept.length === entry.items.length) return null;
  if (kept.length === 0) {
    const others = text.slice(4, entry.from) + text.slice(entry.to + 1, close);
    return edit(state, others.trim() ? { from: entry.from, to: entry.to + 1 } : { from: 0, to: end });
  }
  // Each line goes with the line end before it.
  if (entry.form === "block") return edit(state, entry.items.filter(gone).map((item) => ({ from: item.from - 1, to: item.to })));
  const parts = kept.map((item) => text.slice(item.from, item.to));
  const first = entry.items[0]!;
  if (gone(first)) parts[0] = /^\s*/.exec(text.slice(first.from, first.to))![0] + parts[0]!.trimStart();
  return edit(state, { from: entry.valueFrom + 1, to: entry.valueTo - 1, insert: parts.join(",") });
}
