// The list of notes offered after `[[`.
import { autocompletion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";
import type { NoteName } from "../../../contract/types/NoteName";
import { resolveLink } from "../engine/links";
import { inCode } from "./links";

/** The notes a link can point to, and the note it is written in ("" if that has no file). */
export type Targets = { from: string; notes: NoteName[] };

/** What ends the name part of a link. A name holding one of these cannot be linked to. */
const ENDS = /[[\]|#\n]/;

const wordStarts = (name: string) => [...name].flatMap((_, i) => (i === 0 || /[^\p{L}\p{N}]/u.test(name[i - 1]!) ? [i] : []));

/** The shortest way of writing a link in the note at `from` that reaches `path`. */
function written({ path, name }: NoteName, { from, notes }: Targets) {
  if (resolveLink(notes.map((note) => note.path), from, name).path === path) return name;
  const whole = path.slice(0, -3);
  return whole.includes("/") ? whole : `/${whole}`;
}

function insert(view: EditorView, target: string, from: number, to: number) {
  const rest = view.state.sliceDoc(to, to + 2);
  // An alias or heading already there stays, with its closing brackets.
  const text = /^[|#]/.test(rest) ? target : `${target}]]`;
  view.dispatch({
    changes: { from, to: rest === "]]" ? to + 2 : to, insert: text },
    selection: { anchor: from + text.length },
    userEvent: "input.complete",
  });
}

function list(targets: Targets, from: number, typed: string): CompletionResult {
  const query = typed.toLowerCase();
  const found = targets.notes.flatMap((note) => {
    const name = note.name.toLowerCase();
    if (ENDS.test(name)) return [];
    const at = wordStarts(name).find((i) => name.startsWith(query, i));
    return query && at === undefined ? [] : [{ note, later: at ? 1 : 0 }];
  });
  found.sort((a, b) => a.later - b.later || a.note.name.localeCompare(b.note.name) || a.note.path.localeCompare(b.note.path));
  const options = found.map(({ note }) => ({
    label: note.name,
    detail: note.path.slice(0, Math.max(0, note.path.lastIndexOf("/"))) || undefined,
    apply: (view: EditorView, _: unknown, start: number, end: number) => insert(view, written(note, targets), start, end),
  }));
  // Choosing it closes the link, ready to be followed.
  const none = {
    label: `No note named “${typed}”. Close with ]] and follow it to create it.`,
    type: "nomatch",
    apply: (view: EditorView, _: unknown, start: number, end: number) => insert(view, typed, start, end),
  };
  return {
    from,
    filter: false,
    options: typed && !options.length ? [none] : options,
    // Typing on narrows what was fetched; the notes are not asked for again.
    update: (_, start, end, context) => {
      const now = context.state.sliceDoc(start, end);
      return ENDS.test(now) ? null : list(targets, start, now);
    },
  };
}

export function linkSource(targets: () => Promise<Targets>) {
  return async (context: CompletionContext) => {
    const line = context.state.doc.lineAt(context.pos);
    const open = /\[\[([^[\]|#]*)$/.exec(line.text.slice(0, context.pos - line.from));
    if (!open || inCode(context.state, line.from + open.index)) return null;
    const known = await targets().catch(() => undefined);
    return known ? list(known, context.pos - open[1]!.length, open[1]!) : null;
  };
}

export const linkCompletion = (targets: () => Promise<Targets>) =>
  autocompletion({
    override: [linkSource(targets)],
    icons: false,
    optionClass: (option) => (option.type === "nomatch" ? "cm-nomatch" : ""),
  });
