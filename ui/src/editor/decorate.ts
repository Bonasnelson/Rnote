// What the source looks like: every piece of Markdown stays visible and gets a class.
import { syntaxTree } from "@codemirror/language";
import type { EditorState, Range, Text } from "@codemirror/state";
import { Decoration, ViewPlugin, type DecorationSet, type EditorView, type ViewUpdate } from "@codemirror/view";
import { answers, wikilinks } from "./links";

type Span = { from: number; to: number };

// Advance widths in em of the characters a line mark is made of, in Segoe UI.
const widths: Record<string, number> = { "#": 0.59, ">": 0.68, "-": 0.4, "*": 0.42, "+": 0.68, ".": 0.22, ")": 0.3, " ": 0.27, "\t": 1.1 };

/** Whether a line mark fits the 72px gutter at 18px text. Zoom scales both. */
// shortcut: estimates instead of measuring the DOM; revisit if the note font changes.
const fitsGutter = (mark: string) => [...mark].reduce((em, c) => em + (widths[c] ?? 0.54), 0) * 18 <= 72;

/** The last position of YAML front matter, or -1. The parser does not know it. */
export function frontMatterEnd(doc: Text): number {
  if (doc.line(1).text !== "---") return -1;
  for (let n = 2; n <= Math.min(doc.lines, 200); n++) if (doc.line(n).text === "---") return doc.line(n).to;
  return -1;
}

const inline: Record<string, string> = {
  EmphasisMark: "cm-mark", StrikethroughMark: "cm-mark", CodeMark: "cm-mark", CodeInfo: "cm-mark",
  TaskMarker: "cm-mark", TableDelimiter: "cm-mark", HorizontalRule: "cm-mark",
  StrongEmphasis: "cm-strong", Emphasis: "cm-em", InlineCode: "cm-code",
};

export function marks(state: EditorState, ranges: readonly Span[] = [{ from: 0, to: state.doc.length }]): DecorationSet {
  const { doc } = state;
  const tree = syntaxTree(state);
  const front = frontMatterEnd(doc);
  const out: Range<Decoration>[] = [];
  const mark = (from: number, to: number, cls: string) => {
    if (from < to) out.push(Decoration.mark({ class: cls }).range(from, to));
  };

  for (const range of ranges) {
    const lines = (from: number, to: number, cls: string) => {
      for (let pos = Math.max(from, range.from); pos <= Math.min(to, range.to); ) {
        const line = doc.lineAt(pos);
        out.push(Decoration.line({ class: cls }).range(line.from));
        pos = line.to + 1;
      }
    };
    // The marks that open each line: where they start, where their text begins, list depth.
    const prefixes = new Map<number, { start: number; end: number; depth: number }>();

    if (front >= 0 && range.from <= front) lines(0, front, "cm-front");

    tree.iterate({
      from: range.from,
      to: range.to,
      enter(node) {
        const { name, from, to } = node;
        if (from <= front && name !== "Document") return to > front;

        const heading = /Heading(\d)$/.exec(name);
        if (heading) lines(from, to, `cm-h${Math.min(Number(heading[1]), 3)}`);
        else if (name === "FencedCode" || name === "CodeBlock") lines(from, to, "cm-codeblock");
        else if (name === "Table") lines(from, to, "cm-table");

        if (name === "ListMark" || name === "QuoteMark" || name === "HeaderMark") {
          const line = doc.lineAt(from);
          const prefix = prefixes.get(line.from);
          const opens =
            /^\s*$/.test(doc.sliceString(prefix?.end ?? line.from, from)) &&
            (name !== "HeaderMark" || node.node.parent!.name.startsWith("ATX"));
          if (!opens) mark(from, to, "cm-mark");
          else {
            let end = to;
            while (end < line.to && /[ \t]/.test(doc.sliceString(end, end + 1))) end++;
            let depth = 0;
            if (!prefix && name === "ListMark")
              for (let up = node.node.parent; up; up = up.parent) if (/List$/.test(up.name)) depth++;
            prefixes.set(line.from, { start: prefix?.start ?? from, end, depth: prefix?.depth ?? Math.max(depth - 1, 0) });
          }
        } else if (name === "Link" || name === "Image") {
          const { node: link } = node;
          const brackets = link.getChildren("LinkMark");
          // A bare [word] is no link without an address or a label.
          if (!link.getChild("URL") && !link.getChild("LinkLabel")) return false;
          for (const b of brackets) mark(b.from, b.to, "cm-mark");
          if (brackets.length > 1) mark(brackets[0]!.to, brackets[1]!.from, "cm-link");
          for (const part of [...link.getChildren("URL"), ...link.getChildren("LinkTitle"), ...link.getChildren("LinkLabel")])
            mark(part.from, part.to, "cm-mark");
          return false;
        } else if (name === "Strikethrough") {
          // Only the words: a line through the whole span cannot be taken off its ~~ marks.
          const ends = node.node.getChildren("StrikethroughMark");
          if (ends.length === 2) mark(ends[0]!.to, ends[1]!.from, "cm-strike");
        } else if (name === "URL") mark(from, to, "cm-link");
        else if (inline[name]) mark(from, to, inline[name]);
        return true;
      },
    });

    for (const [lineFrom, { start, end, depth }] of prefixes) {
      const hung = fitsGutter(doc.sliceString(start, end).trimStart());
      mark(start, end, hung ? "cm-hang" : "cm-mark");
      if (hung && depth > 0 && start > lineFrom) {
        out.push(Decoration.line({ class: "cm-nest", attributes: { style: `--depth: ${depth}` } }).range(lineFrom));
        mark(lineFrom, start, "cm-indent");
      }
    }

    // [[Links]] are not Markdown, so they are found in the text outside code.
    const known = state.field(answers, false);
    for (const link of wikilinks(state, range.from, range.to)) {
      const status = known?.get(link.target)?.status;
      const kind = status === "found" ? " cm-found" : status === "missing" ? " cm-missing" : "";
      mark(link.from, link.from + 2, "cm-mark");
      out.push(
        Decoration.mark({ class: `cm-wikilink${kind}`, attributes: { title: "Ctrl+click to open" } }).range(link.from + 2, link.to - 2),
      );
      mark(link.to - 2, link.to, "cm-mark");
    }
  }
  return Decoration.set(out, true);
}

/** Decorates only the lines on screen, so long notes stay quick. */
export const highlighter = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = marks(view.state, view.visibleRanges);
    }
    update(u: ViewUpdate) {
      const answered = u.startState.field(answers, false) !== u.state.field(answers, false);
      if (u.docChanged || u.viewportChanged || answered || syntaxTree(u.startState) !== syntaxTree(u.state))
        this.decorations = marks(u.state, u.view.visibleRanges);
    }
  },
  { decorations: (v) => v.decorations },
);
