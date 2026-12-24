// Formatting commands: each adds or removes Markdown marks, as one undo step.
import { isolateHistory } from "@codemirror/commands";
import { ensureSyntaxTree, syntaxTree } from "@codemirror/language";
import type { ChangeSet, ChangeSpec, EditorState, Line, TransactionSpec } from "@codemirror/state";
import type { EditorView, KeyBinding } from "@codemirror/view";
import { frontMatterEnd } from "./decorate";

export type Format = "bold" | "italic" | "strike" | "h1" | "h2" | "h3" | "bullets" | "numbers" | "tasks" | "link" | "table" | "clear";

type Span = { from: number; to: number };
type Node = ReturnType<typeof syntaxTree>["topNode"];
type Pick = (changes: ChangeSet) => { anchor: number; head?: number };
type Edit = { changes: ChangeSpec[]; select?: Pick };

/** The same words, inside any marks just added. */
const keep =
  (from: number, to: number): Pick =>
  (changes) => {
    const anchor = changes.mapPos(from, 1);
    return { anchor, head: from === to ? anchor : Math.max(anchor, changes.mapPos(to, -1)) };
  };

const inline = {
  bold: ["**", "StrongEmphasis"],
  italic: ["*", "Emphasis"],
  strike: ["~~", "Strikethrough"],
} as const;

// What opens a line: indent and quote marks, then a heading, task or list mark.
const opening = /^([ \t]*(?:>[ \t]?)*[ \t]*)(#{1,6}(?:[ \t]+|$)|[-*+][ \t]+\[[ xX]\](?:[ \t]+|$)|[-*+](?:[ \t]+|$)|\d+[.)](?:[ \t]+|$))?/;
const spans = /^(StrongEmphasis|Emphasis|Strikethrough|InlineCode|Link|Image)$/;
const address = /^(https?:\/\/|www\.|mailto:)\S+$/;
const noteLink = /\[\[[^[\]]+\]\]/g;

/** Every syntax node that touches the range. */
function touching(state: EditorState, from: number, to: number): Node[] {
  const tree = ensureSyntaxTree(state, state.doc.lineAt(to).to, 200) ?? syntaxTree(state);
  const found: Node[] = [];
  tree.iterate({ from, to, enter: (ref) => void found.push(ref.node) });
  return found;
}

const inside = (at: Span, outer: Span) => outer.from <= at.from && outer.to >= at.to;

/** Grown to take in any span it would otherwise cut in half. */
function widen(at: Span, nodes: Node[]): Span {
  let { from, to } = at;
  for (const node of nodes) {
    if (!spans.test(node.name)) continue;
    if (node.from < from && node.to > from && node.to < to) from = node.from;
    if (node.from > from && node.from < to && node.to > to) to = node.to;
  }
  return { from, to };
}

/** The `[[note links]]` on a line. */
const noteLinks = (line: Line): Span[] => [...line.text.matchAll(noteLink)].map((m) => ({ from: line.from + m.index, to: line.from + m.index + m[0].length }));

/** A mark written into a link or an address breaks it, so grow to go around the whole of it. */
function around(at: Span, line: Line, nodes: Node[]): Span {
  const atoms: [Span, Span][] = noteLinks(line).map((link) => [link, link]);
  for (const node of nodes) {
    if (node.name === "Image") atoms.push([node, node]);
    else if (node.name === "URL") atoms.push([node, node.parent?.name === "Link" ? node.parent : node]);
  }
  let { from, to } = at;
  for (const [hit, grown] of atoms)
    if (from < hit.to && to > hit.from) [from, to] = [Math.min(from, grown.from), Math.max(to, grown.to)];
  return { from, to };
}

/** Takes the two marks off a bold, italic or struck span. */
function unmark(node: Node): ChangeSpec[] {
  const marks = node.getChildren(node.name === "Strikethrough" ? "StrikethroughMark" : "EmphasisMark");
  return [marks[0]!, marks[marks.length - 1]!].map(({ from, to }) => ({ from, to }));
}

/** The pair just added around the caret, with nothing in it yet: the parser does not see it. */
function emptyPair(state: EditorState, at: number, mark: string): boolean {
  const line = state.doc.lineAt(at);
  const before = line.text.slice(0, at - line.from);
  const after = line.text.slice(at - line.from);
  if (mark === "~~") return before.endsWith(mark) && after.startsWith(mark);
  const stars = Math.min(/\**$/.exec(before)![0].length, /^\**/.exec(after)![0].length);
  return mark === "**" ? stars >= 2 : stars === 1 || stars === 3;
}

function wrap(state: EditorState, what: keyof typeof inline): Edit | null {
  const [mark, name] = inline[what];
  const { doc, selection } = state;
  const { from, to, head, empty } = selection.main;
  const word = empty ? state.wordAt(head) : null;
  if (empty && !word) {
    if (emptyPair(state, head, mark)) return { changes: [{ from: head - mark.length, to: head + mark.length }] };
    return { changes: [{ from: head, insert: mark + mark }], select: () => ({ anchor: head + mark.length }) };
  }
  const range = word ?? { from, to };
  const nodes = touching(state, doc.lineAt(range.from).from, doc.lineAt(range.to).to);

  // One stretch of words for each line, clear of its marks and of spaces.
  const parts: Span[] = [];
  const lines: Line[] = [];
  for (let n = doc.lineAt(range.from).number; n <= doc.lineAt(range.to).number; n++) lines.push(doc.line(n));
  const { safe } = blocks(state, lines);
  for (const line of lines) {
    // In a table only the words of one cell may be marked; rules and underlines never.
    const inTable = nodes.some((node) => node.name === "Table" && node.from <= line.to && node.to >= line.from);
    if (!safe.includes(line) && !inTable) continue;
    if (inTable && (/^[\s|:-]+$/.test(line.text) || doc.sliceString(Math.max(range.from, line.from), Math.min(range.to, line.to)).includes("|"))) continue;
    let s = Math.max(range.from, line.from + opening.exec(line.text)![0].length);
    let e = Math.min(range.to, line.to);
    while (s < e && /\s/.test(doc.sliceString(s, s + 1))) s++;
    while (s < e && /\s/.test(doc.sliceString(e - 1, e))) e--;
    if (s < e) parts.push({ from: s, to: e });
  }
  if (!parts.length) return null;
  if (parts.some((p) => nodes.some((n) => n.name === "InlineCode" && n.from < p.from && n.to > p.to))) return null;

  const covering = parts.map((p) => nodes.find((n) => n.name === name && inside(p, n)));
  const remove = covering.every(Boolean);
  const changes: ChangeSpec[] = remove ? [...new Map(covering.map((n) => [n!.from, n!])).values()].flatMap(unmark) : [];
  const wides = parts.map((part, i) => (covering[i] ? part : widen(around(part, doc.lineAt(part.from), nodes), nodes)));
  if (!remove)
    wides.forEach((wide, i) => {
      if (covering[i]) return;
      for (const node of nodes) if (node.name === name && inside(node, wide)) changes.push(...unmark(node));
      changes.push({ from: wide.from, insert: mark }, { from: wide.to, insert: mark });
    });
  const first = wides[0]!;
  const kept = keep(first.from, wides[wides.length - 1]!.to);
  const select: Pick = empty
    ? // A caret at the start of a word goes after the new mark, anywhere else before it.
      (done) => ({ anchor: done.mapPos(head, head === first.from ? 1 : -1) })
    : (done) => {
        // A mark taken off the very start and the new one put there read as one replacement.
        const picked = kept(done);
        return covering[0] ? picked : { ...picked, anchor: done.mapPos(first.from, -1) + mark.length };
      };
  return { changes, select };
}

/** The lines the selection is on; one that only reaches the start of a line does not count it. */
function touched(state: EditorState): Line[] {
  const { from, to, empty } = state.selection.main;
  const last = state.doc.lineAt(!empty && to === state.doc.lineAt(to).from ? to - 1 : to).number;
  const lines: Line[] = [];
  for (let n = state.doc.lineAt(from).number; n <= last; n++) lines.push(state.doc.line(n));
  return lines;
}

/** For the touched lines: which may take a line mark, and the underlines of underlined headings. */
function blocks(state: EditorState, lines: Line[]) {
  const nodes = touching(state, lines[0]!.from, lines[lines.length - 1]!.to);
  const setext = nodes
    .filter((n) => n.name.startsWith("SetextHeading"))
    .map((n) => {
      const under = state.doc.lineAt(n.getChild("HeaderMark")!.from);
      return { from: n.from, under, level: Number(n.name.slice(-1)) };
    });
  const safe = lines.filter(
    (line) =>
      !setext.some((s) => s.under.from === line.from) &&
      !nodes.some((n) => (n.name === "Table" || n.name === "HorizontalRule") && n.from <= line.to && n.to >= line.from),
  );
  const heading = (line: Line) => setext.find((s) => line.from >= state.doc.lineAt(s.from).from && line.from < s.under.from);
  const drop = (changed: Line[]): ChangeSpec[] =>
    [...new Set(changed.map(heading))].filter((s) => s !== undefined).map((s) => ({ from: s.under.from - 1, to: s.under.to }));
  return { nodes, safe, heading, drop };
}

function lineMarks(state: EditorState, what: Format): Edit | null {
  const all = touched(state);
  const { safe, heading, drop } = blocks(state, all);
  const targets = safe.filter((line) => all.length === 1 || line.text.trim());
  if (!targets.length) return null;
  const level = what.startsWith("h") ? Number(what[1]) : 0;
  const kind = (line: Line) => {
    const under = heading(line);
    if (under) return `h${under.level}`;
    const mark = opening.exec(line.text)![2] ?? "";
    if (mark.startsWith("#")) return `h${mark.trimEnd().length}`;
    if (mark.includes("[")) return "tasks";
    if (/^\d/.test(mark)) return "numbers";
    return mark ? "bullets" : "";
  };
  const off = targets.every((line) => kind(line) === what);
  const counts = new Map<number, number>();
  const changes = targets.map((line) => {
    const [, lead = "", old = ""] = opening.exec(line.text)!;
    let mark = "";
    if (!off) {
      if (level) mark = "#".repeat(level) + " ";
      else if (what === "bullets") mark = "- ";
      // A task that is already ticked stays ticked.
      else if (what === "tasks") mark = kind(line) === "tasks" ? old : "- [ ] ";
      else {
        for (const depth of counts.keys()) if (depth > lead.length) counts.delete(depth);
        const n = (counts.get(lead.length) ?? 0) + 1;
        counts.set(lead.length, n);
        mark = `${n}. `;
      }
    }
    // A heading cannot be indented.
    const kept = level ? lead.replace(/^[ \t]+/, "") : lead;
    if (kept !== lead) return { from: line.from, to: line.from + lead.length + old.length, insert: kept + mark };
    return { from: line.from + lead.length, to: line.from + lead.length + old.length, insert: mark };
  });
  // The selection stays off the marks and off a line it only reaches the start of.
  const { from, to, empty } = state.selection.main;
  const first = all[0]!;
  const start = Math.max(from, first.from + opening.exec(first.text)![0].length);
  const end = empty ? start : Math.max(start, Math.min(to, all[all.length - 1]!.to));
  return { changes: [...changes, ...drop(targets)], select: keep(start, end) };
}

function link(state: EditorState): Edit | null {
  const { doc } = state;
  let { from, to } = state.selection.main;
  const line = doc.lineAt(from);
  if (to > line.to) return null;
  if (noteLinks(line).some((note) => from < note.to && to > note.from)) return null;
  const nodes = touching(state, line.from, line.to);
  if (nodes.some((n) => (n.name === "Image" || n.name === "InlineCode") && inside({ from, to }, n))) return null;

  const existing = nodes.find((n) => n.name === "Link" && n.getChild("URL") && inside({ from, to }, n));
  if (existing) {
    const [open, close] = existing.getChildren("LinkMark");
    const words = close!.from - open!.to;
    return {
      changes: [{ from: existing.from, to: open!.to }, { from: close!.from, to: existing.to }],
      select: () => ({ anchor: existing.from, head: existing.from + words }),
    };
  }
  if (from === to) {
    const found = nodes.find((n) => n.name === "URL" && inside({ from, to }, n)) ?? state.wordAt(from);
    if (found) ({ from, to } = found);
  } else {
    while (from < to && /\s/.test(doc.sliceString(from, from + 1))) from++;
    while (from < to && /\s/.test(doc.sliceString(to - 1, to))) to--;
    // A mark at the start of the line stays outside the link.
    from = Math.min(to, Math.max(from, line.from + opening.exec(line.text)![0].length));
    ({ from, to } = widen({ from, to }, nodes));
  }
  const chosen = doc.sliceString(from, to);
  const [words, url] = address.test(chosen) ? ["text", chosen] : [chosen || "text", "url"];
  // Whichever of the two was filled in with a placeholder is selected, ready to be typed over.
  const at = address.test(chosen) ? 1 : words.length + 3;
  return {
    changes: [{ from, to, insert: `[${words}](${url})` }],
    select: () => ({ anchor: from + at, head: from + at + (address.test(chosen) ? words : url).length }),
  };
}

const blank = "|     |     |\n| --- | --- |\n|     |     |";

function table(state: EditorState): Edit {
  const { doc } = state;
  const lines = touched(state);
  let line = lines[lines.length - 1]!;
  // Never inside a table, list, quote or underlined heading: after it.
  for (const node of touching(state, line.from, line.to))
    if (/^(Table|BulletList|OrderedList|Blockquote|SetextHeading\d)$/.test(node.name)) line = doc.lineAt(Math.max(node.to, line.to));
  const filled = (n: number) => n >= 1 && n <= doc.lines && doc.line(n).text.trim() !== "";
  const empty = !line.text.trim();
  const before = empty ? (filled(line.number - 1) ? "\n" : "") : "\n\n";
  const after = filled(line.number + 1) ? "\n" : "";
  const from = empty ? line.from : line.to;
  return { changes: [{ from, to: line.to, insert: before + blank + after }], select: () => ({ anchor: from + before.length + 2 }) };
}

function clear(state: EditorState): Edit | null {
  const all = touched(state);
  const { nodes, safe, drop } = blocks(state, all);
  const changes: ChangeSpec[] = [];
  for (const line of safe) {
    const [prefix, lead = "", mark] = opening.exec(line.text)!;
    if (mark || lead.includes(">")) changes.push({ from: line.from, to: line.from + prefix.length });
  }
  changes.push(...drop(safe));
  const images = nodes.filter((n) => n.name === "Image");
  for (const node of nodes) {
    if (images.some((image) => inside(node, image))) continue;
    if (/^(StrongEmphasis|Emphasis|Strikethrough)$/.test(node.name)) changes.push(...unmark(node));
    else if (node.name === "Link" && node.getChild("URL")) {
      const [open, close] = node.getChildren("LinkMark");
      changes.push({ from: node.from, to: open!.to }, { from: close!.from, to: node.to });
    }
  }
  return { changes };
}

/** What the command does to the text, or null if it does nothing here. */
export function format(state: EditorState, what: Format): TransactionSpec | null {
  if (state.readOnly) return null;
  const { main } = state.selection;
  if (main.from <= frontMatterEnd(state.doc)) return null;
  const lines = touched(state);
  if (touching(state, lines[0]!.from, lines[lines.length - 1]!.to).some((n) => n.name === "FencedCode" || n.name === "CodeBlock")) return null;

  const edit =
    what === "bold" || what === "italic" || what === "strike" ? wrap(state, what)
    : what === "link" ? link(state)
    : what === "table" ? table(state)
    : what === "clear" ? clear(state)
    : lineMarks(state, what);
  if (!edit) return null;
  const changes = state.changes(edit.changes);
  if (changes.empty) return null;
  const selection = (edit.select ?? keep(main.from, main.to))(changes);
  return { changes, selection, annotations: isolateHistory.of("full"), userEvent: "input.format", scrollIntoView: true };
}

/** Runs a command on the view. The key counts as used even when nothing changes. */
export function applyFormat(view: EditorView, what: Format): boolean {
  if (view.composing) return true;
  const spec = format(view.state, what);
  if (spec) view.dispatch(spec);
  return true;
}

export const formatKeymap: KeyBinding[] = (
  [["Mod-b", "bold"], ["Mod-i", "italic"], ["Mod-k", "link"]] as const
).map(([key, what]) => ({ key, run: (view) => applyFormat(view, what) }));
