// What the note looks like: Markdown gets a class, and its marks are only drawn on the lines being edited.
import { isolateHistory } from "@codemirror/commands";
import { syntaxTree } from "@codemirror/language";
import { Prec, type EditorState, type Extension, type Range, type Text, type TransactionSpec } from "@codemirror/state";
import { Decoration, EditorView, keymap, ViewPlugin, WidgetType, type DecorationSet, type ViewUpdate } from "@codemirror/view";
import picture from "@fluentui/svg-icons/icons/image_16_regular.svg?raw";
import { answers, wikilinks, type Wikilink } from "./links";
import { attention, isShown, showing } from "./shown";

type Span = { from: number; to: number };

// Advance widths in em of the characters a line mark is made of, in Segoe UI.
const widths: Record<string, number> = { "#": 0.59, ">": 0.68, "-": 0.4, "*": 0.42, "+": 0.68, ".": 0.22, ")": 0.3, " ": 0.27, "\t": 1.1 };

/** Whether a line mark fits the 72px gutter at 18px text. Zoom scales both. */
// shortcut: estimates instead of measuring the DOM; revisit if the note font changes.
const fitsGutter = (mark: string) => [...mark].reduce((em, c) => em + (widths[c] ?? 0.54), 0) * 18 <= 72;

/** By text, which never changes: this is asked several times for every key typed. */
const fronts = new WeakMap<Text, number>();

/** The last position of YAML front matter, or -1. The parser does not know it. */
export function frontMatterEnd(doc: Text): number {
  let end = fronts.get(doc);
  if (end === undefined) fronts.set(doc, (end = findFrontMatterEnd(doc)));
  return end;
}

function findFrontMatterEnd(doc: Text): number {
  if (doc.line(1).text !== "---") return -1;
  for (let n = 2; n <= Math.min(doc.lines, 200); n++) if (doc.line(n).text === "---") return doc.line(n).to;
  return -1;
}

/** Ticks or unticks the task on the line at `pos`: one character, and one step to undo. */
export function toggleTask(state: EditorState, pos: number): TransactionSpec | undefined {
  if (state.readOnly) return;
  const line = state.doc.lineAt(pos);
  let box = -1;
  syntaxTree(state).iterate({
    from: line.from,
    to: line.to,
    enter: ({ name, from }) => void (name === "TaskMarker" && from >= line.from && (box = from + 1)),
  });
  if (box < 0) return;
  const insert = state.sliceDoc(box, box + 1) === " " ? "x" : " ";
  return { changes: { from: box, to: box + 1, insert }, annotations: isolateHistory.of("full"), userEvent: "input.task" };
}

const tick = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5 6.5 11.5 12.5 4.5"/></svg>';

/** What stands for the marks that open a line: a bullet, a number, or the box of a task. */
class Opening extends WidgetType {
  constructor(
    readonly text: string,
    /** Whether the task is done, or null for no task. */
    readonly box: boolean | null,
    readonly hung: boolean,
    readonly locked: boolean,
  ) {
    super();
  }
  override eq(other: Opening) {
    return this.box === other.box && this.fits(other);
  }
  private fits(other: Opening) {
    return this.text === other.text && this.hung === other.hung && this.locked === other.locked;
  }
  toDOM(view: EditorView) {
    const dom = document.createElement("span");
    dom.className = this.hung ? "cm-hang" : "cm-mark";
    dom.textContent = this.text;
    if (this.box === null) return dom;
    const box = document.createElement("span");
    box.className = "cm-task";
    box.setAttribute("role", "checkbox");
    box.setAttribute("aria-label", "Done");
    box.setAttribute("aria-checked", String(this.box));
    if (this.locked) box.setAttribute("aria-disabled", "true");
    box.innerHTML = tick;
    // The caret and the focus stay where they are.
    box.addEventListener("mousedown", (event) => event.preventDefault());
    box.addEventListener("click", () => {
      const spec = toggleTask(view.state, view.posAtDOM(dom));
      if (spec) view.dispatch(spec);
    });
    dom.append(box);
    return dom;
  }
  /** The box on screen stays, so that its tick can draw itself. */
  override updateDOM(dom: HTMLElement, _: EditorView, was: Opening) {
    if (this.box === null || was.box === null || !this.fits(was)) return false;
    dom.querySelector(".cm-task")!.setAttribute("aria-checked", String(this.box));
    return true;
  }
  override ignoreEvent(event: Event) {
    return !!(event.target as Element).closest(".cm-task");
  }
}

/** Stands for the `![` of an image, which is not shown itself. */
class Picture extends WidgetType {
  override eq() {
    return true;
  }
  toDOM() {
    const dom = document.createElement("span");
    dom.className = "cm-picture";
    dom.setAttribute("role", "img");
    dom.setAttribute("aria-label", "Image");
    dom.innerHTML = picture;
    return dom;
  }
  override ignoreEvent() {
    return false;
  }
}

const hidden = Decoration.replace({});
const image = Decoration.replace({ widget: new Picture() });

/** Marks around or inside words. The language of a code block is not one: it stays as its label. */
const syntaxMarks = /^(Emphasis|Strikethrough|Code|Header|List|Quote)Mark$/;
const inline: Record<string, string> = {
  CodeInfo: "cm-mark", StrongEmphasis: "cm-strong", Emphasis: "cm-em", InlineCode: "cm-code", TableHeader: "cm-strong",
};

/** The words of a [[link]]: its alias, or else its target. */
function linkWords({ from, to }: Wikilink, doc: Text): Span {
  const [start, end] = [from + 2, to - 2];
  const source = doc.sliceString(start, end);
  const bar = source.indexOf("|");
  if (bar < 0) return { from: start, to: end };
  if (source.slice(bar + 1).trim()) return { from: start + bar + 1, to: end };
  return { from: start, to: start + bar };
}

/** Characters that take up to two and a half places in a row of code, and those that take none. */
const wide = /[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}\p{Script=Hangul}\p{Emoji_Presentation}]/u;
const none = /[\p{M}\u200d]/u;
const places = (text: string) => [...text].reduce((sum, c) => sum + (none.test(c) ? 0 : wide.test(c) ? 2.5 : 1), 0);

/** Where a table is too wide, the part of a column beyond this many characters gives way first. */
const least = 12;

/** The ranges with every table in them whole, as each row depends on the widest cells of all. */
// shortcut: reads all rows for every key typed, about 60 ms for 2,000 rows; keep the widths by row if tables get that long.
function wholeTables(state: EditorState, ranges: readonly Span[]): Span[] {
  const out: Span[] = [];
  for (let { from, to } of ranges) {
    syntaxTree(state).iterate({
      from,
      to,
      enter(node) {
        if (node.name !== "Table") return;
        [from, to] = [Math.min(from, node.from), Math.max(to, node.to)];
        return false;
      },
    });
    const last = out.at(-1);
    if (last && from <= last.to) last.to = Math.max(last.to, to);
    else out.push({ from, to });
  }
  return out;
}

/** `ticked` is a place in the task that was just ticked, whose line draws itself through the words. */
export function marks(
  state: EditorState,
  ranges: readonly Span[] = [{ from: 0, to: state.doc.length }],
  ticked = -1,
): DecorationSet {
  const { doc } = state;
  const tree = syntaxTree(state);
  const front = frontMatterEnd(doc);
  const known = state.field(answers, false);
  const out: Range<Decoration>[] = [];
  const mark = (from: number, to: number, cls: string, title?: string) => {
    if (from < to) out.push(Decoration.mark({ class: cls, ...(title && { attributes: { title } }) }).range(from, to));
  };
  const lineClass = (at: number, cls: string) => void out.push(Decoration.line({ class: cls }).range(at));

  for (const range of wholeTables(state, ranges)) {
    const lines = (from: number, to: number, cls: string) => {
      for (let pos = Math.max(from, range.from); pos <= Math.min(to, range.to); ) {
        const line = doc.lineAt(pos);
        lineClass(line.from, cls);
        pos = line.to + 1;
      }
    };
    /** A panel behind whole lines, round at its two ends. */
    const block = (from: number, to: number, cls: string) => {
      lines(from, to, cls);
      const [first, last] = [doc.lineAt(from).from, doc.lineAt(to).from];
      if (first >= range.from) lineClass(first, "cm-first");
      if (last <= range.to) lineClass(last, "cm-last");
    };

    /** What is not drawn while no line is edited, by the start of its line: a table keeps its columns. */
    const gone = new Map<number, Span[]>();
    /** The cells of the table being read, with their widths in characters. */
    let cells: { from: number; to: number; column: number; width: number; lead: number }[] = [];
    /** Markdown's own characters: muted on a line being edited, not drawn on any other. */
    const syntax = (from: number, to: number, instead = hidden) => {
      while (from < to) {
        const line = doc.lineAt(from);
        const end = Math.min(to, line.to);
        // A picture takes the room of its `![`.
        if (from < end && instead === hidden) gone.set(line.from, [...(gone.get(line.from) ?? []), { from, to: end }]);
        if (isShown(state, from, end)) mark(from, end, "cm-mark");
        else if (from < end) out.push(instead.range(from, end));
        from = line.to + 1;
      }
    };

    // The marks that open each line: where they start, where their text begins, list depth,
    // and what stands for them while they are hidden.
    const prefixes = new Map<number, { start: number; end: number; depth: number; text: string; box: boolean | null }>();
    const afterSpace = (at: number, end: number) => {
      while (at < end && /[ \t]/.test(doc.sliceString(at, at + 1))) at++;
      return at;
    };
    const quotes = new Set<number>();

    if (front >= 0 && range.from <= front) lines(0, front, "cm-front");

    // [[Links]] are not Markdown, so they are found in the text outside code.
    const links = wikilinks(state, range.from, range.to);
    for (const link of links) {
      const status = known?.get(link.target)?.status;
      const kind = status === "found" ? " cm-found" : status === "missing" ? " cm-missing" : "";
      const whole = { from: link.from + 2, to: link.to - 2 };
      const words = isShown(state, link.from, link.to) ? whole : linkWords(link, doc);
      if (doc.sliceString(words.from, words.to).trim()) {
        syntax(link.from - Number(link.embed), words.from);
        syntax(words.to, link.to);
      }
      mark(words.from, words.to, `cm-wikilink${kind}`, "Ctrl+click to open");
    }

    tree.iterate({
      from: range.from,
      to: range.to,
      enter(node) {
        const { name, from, to } = node;
        if (from <= front && name !== "Document") return to > front;
        // A note's name is not Markdown.
        if (name !== "TableCell" && links.some((link) => from >= link.from && to <= link.to)) return false;

        const heading = /Heading(\d)$/.exec(name);
        if (heading) lines(from, to, `cm-h${Math.min(Number(heading[1]), 3)}`);
        else if (name === "FencedCode" || name === "CodeBlock") block(from, to, "cm-codeblock");
        else if (name === "Table") block(from, to, "cm-table");
        else if (name === "Blockquote") {
          lines(from, to, "cm-quote");
          quotes.add(doc.lineAt(from).from);
        }

        if (name === "ListMark" || name === "QuoteMark" || name === "HeaderMark") {
          const line = doc.lineAt(from);
          const prefix = prefixes.get(line.from);
          const opens =
            /^\s*$/.test(doc.sliceString(prefix?.end ?? line.from, from)) &&
            (name !== "HeaderMark" || node.node.parent!.name.startsWith("ATX"));
          if (!opens) syntax(from, to);
          else {
            const end = afterSpace(to, line.to);
            let depth = 0;
            if (!prefix && name === "ListMark")
              for (let up = node.node.parent; up; up = up.parent) if (/List$/.test(up.name)) depth++;
            const source = doc.sliceString(from, end);
            const text = name !== "ListMark" ? "" : /^\d/.test(source) ? source : "• ";
            prefixes.set(line.from, {
              start: prefix?.start ?? from,
              end,
              depth: prefix?.depth ?? Math.max(depth - 1, 0),
              text: (prefix?.text ?? "") + text,
              box: null,
            });
          }
        } else if (name === "TaskMarker") {
          const line = doc.lineAt(from);
          const prefix = prefixes.get(line.from);
          if (prefix) {
            prefix.end = afterSpace(to, line.to);
            prefix.text = prefix.text.replace(/• $/, "");
            prefix.box = doc.sliceString(from + 1, from + 2) !== " ";
          }
        } else if (name === "Task") {
          // From after the box and its space.
          if (doc.sliceString(from + 1, from + 2) !== " ")
            mark(from + 4, to, from <= ticked && ticked <= to ? "cm-done cm-ticked" : "cm-done");
        } else if (name === "Link" || name === "Image") {
          const { node: link } = node;
          const [open, close] = link.getChildren("LinkMark");
          const url = link.getChild("URL");
          // A bare [word] is no link without an address or a label.
          if (open && close && (url || link.getChild("LinkLabel"))) {
            // With no words to show, the source is all there is to see.
            if (!doc.sliceString(open.to, close.from).trim()) mark(from, to, "cm-mark");
            else {
              syntax(from, open.to, name === "Image" ? image : hidden);
              mark(open.to, close.from, name === "Image" ? "cm-mark" : "cm-link", url ? doc.sliceString(url.from, url.to) : undefined);
              syntax(close.from, to);
            }
          }
        } else if (name === "Strikethrough") {
          // Only the words: a line through the whole span cannot be taken off its ~~ marks.
          const ends = node.node.getChildren("StrikethroughMark");
          if (ends.length === 2) mark(ends[0]!.to, ends[1]!.from, "cm-strike");
        } else if (name === "URL") {
          if (!/^(Link|Image)$/.test(node.node.parent!.name)) mark(from, to, "cm-link");
        } else if (name === "LinkMark") {
          if (node.node.parent!.name === "Autolink") syntax(from, to);
        } else if (name === "Escape") syntax(from, from + 1);
        else if (name === "HorizontalRule") {
          if (!isShown(state, from, to)) lineClass(doc.lineAt(from).from, "cm-hr");
          syntax(from, to);
        } else if (name === "TableDelimiter") {
          // The bars are drawn with their row, and the line under the header as one line.
          if (doc.sliceString(from, to) !== "|") {
            if (!isShown(state, from, to)) lineClass(doc.lineAt(from).from, "cm-rule");
            syntax(from, to);
          }
        } else if (syntaxMarks.test(name)) syntax(from, to);
        else if (inline[name]) mark(from, to, inline[name]);
        return true;
      },
      leave({ name, from, to, node }) {
        if (name === "TableHeader" || name === "TableRow") {
          const shown = isShown(state, from, to);
          const unseen = (gone.get(doc.lineAt(from).from) ?? []).sort((a, b) => a.from - b.from);
          // The bar of [[a note|its words]] ends no cell.
          const bars = node.getChildren("TableDelimiter").filter((bar) => !unseen.some((span) => span.from <= bar.from && bar.to <= span.to));
          let at = from;
          let column = 0;
          const cell = (end: number) => {
            let text = "";
            let pos = at;
            for (const span of unseen)
              if (span.from >= at && span.to <= end) {
                text += doc.sliceString(pos, span.from);
                pos = span.to;
              }
            // The space after a bar stays outside, so that every line of a long cell starts under its first word.
            const lead = Number(doc.sliceString(at, at + 1) === " ");
            cells.push({ from: at + lead, to: end, column: column++, width: places(text + doc.sliceString(pos, end)), lead });
          };
          for (const bar of bars) {
            // None at the two ends of a row.
            const opens = !doc.sliceString(from, bar.from).trim();
            if (!opens) cell(bar.from);
            mark(bar.from, bar.to, shown ? "cm-mark" : opens || !doc.sliceString(bar.to, to).trim() ? "cm-gap" : "cm-gap cm-bar");
            at = bar.to;
          }
          if (doc.sliceString(at, to).trim()) cell(to);
        } else if (name === "Table") {
          const widths: number[] = [];
          for (const { column, width } of cells) widths[column] = Math.max(widths[column] ?? 0, width);
          const sum = (part: (width: number) => number) => widths.reduce((all, width) => all + part(width), 0);
          const floors = sum((width) => Math.min(width, least));
          const beyond = sum((width) => Math.max(width - least, 0)) || 1;
          // A quarter of a place to spare in each cell, and one at the end.
          const bars = widths.length * 1.25 + 2;
          for (const { from, to, column, lead } of cells) {
            if (isShown(state, from, to)) continue;
            const width = widths[column]!;
            const share = (Math.max(width - least, 0) / beyond).toFixed(4);
            const style = `--width: ${width}; --floor: ${Math.min(width, least)}; --floors: ${floors}; --share: ${share}; --bars: ${bars}; --lead: ${lead}`;
            // The first of all there, so that what is in a cell is drawn inside it.
            out.push(Decoration.mark({ class: from < to ? "cm-cell" : "cm-empty", attributes: { style }, inclusiveStart: true }).range(from, Math.max(to, from + 1)));
          }
          cells = [];
        }
      },
    });

    for (const [lineFrom, { start, end, depth, text, box }] of prefixes) {
      const source = doc.sliceString(start, end);
      const hung = fitsGutter(source.trimStart());
      if (isShown(state, start, end) || (box === null && text === source)) mark(start, end, hung ? "cm-hang" : "cm-mark");
      else if (text || box !== null)
        out.push(Decoration.replace({ widget: new Opening(text, box, hung, state.readOnly) }).range(start, end));
      else {
        syntax(start, end);
        if (quotes.has(lineFrom)) lineClass(lineFrom, "cm-quoted");
      }
      if (hung && depth > 0 && start > lineFrom) {
        out.push(Decoration.line({ class: "cm-nest", attributes: { style: `--depth: ${depth}` } }).range(lineFrom));
        mark(lineFrom, start, "cm-indent");
      }
    }
  }
  return Decoration.set(out, true);
}

/** Decorates only the lines on screen, so long notes stay quick. */
const drawing = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    ticked = -1;
    constructor(view: EditorView) {
      this.decorations = marks(view.state, view.visibleRanges);
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.viewportChanged) this.ticked = -1;
      if (u.transactions.some((tr) => tr.isUserEvent("input.task"))) u.changes.iterChangedRanges((_from, _to, at) => (this.ticked = at));
      const changed =
        u.startState.field(answers, false) !== u.state.field(answers, false) ||
        u.startState.field(attention).lines !== u.state.field(attention).lines ||
        syntaxTree(u.startState) !== syntaxTree(u.state);
      if (u.docChanged || u.viewportChanged || changed)
        this.decorations = marks(u.state, u.view.visibleRanges, this.ticked);
    }
  },
  { decorations: (v) => v.decorations },
);

/** Puts the caret at the end of front matter that is out of sight, which shows it. */
function enterFrontMatter(view: EditorView): boolean {
  const { state } = view;
  const end = frontMatterEnd(state.doc);
  if (end < 0 || !state.selection.main.empty || isShown(state, 0, end)) return false;
  view.dispatch({ selection: { anchor: end }, scrollIntoView: true });
  return true;
}

/** Front matter out of sight. Only the state can hide whole lines, not a view plugin. */
const frontMatter: Extension = [
  EditorView.decorations.compute(["doc", attention], (state) => {
    const end = frontMatterEnd(state.doc);
    return end < 0 || isShown(state, 0, end) ? Decoration.none : Decoration.set(Decoration.replace({ block: true }).range(0, end));
  }),
  Prec.highest(
    keymap.of([
      // A Backspace at the first line would join it with the hidden `---` and break the front matter:
      // the first press only brings it into sight.
      ...["Backspace", "Shift-Backspace", "Mod-Backspace"].map((key) => ({
        key,
        run: (view: EditorView) => view.state.selection.main.head === frontMatterEnd(view.state.doc) + 1 && enterFrontMatter(view),
      })),
      // From its last line up, not from its first.
      {
        key: "ArrowUp",
        run: (view) => view.moveVertically(view.state.selection.main, false).head <= frontMatterEnd(view.state.doc) && enterFrontMatter(view),
      },
    ]),
  ),
];

export const highlighter: Extension = [showing, frontMatter, drawing];
