// The menu of commands typed with `/`.
import { startCompletion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";
import { applyFormat, type Format } from "../editor/format";
import { inCode } from "../editor/links";

type Command = { label: string; detail?: string; run: (view: EditorView) => void };

/** Writes `marked` at the caret, leaving it where `|` stands. A block gets lines of its own. */
export function write(view: EditorView, marked: string, block = false) {
  const { from, to } = view.state.selection.main;
  const line = view.state.doc.lineAt(from);
  if (block) {
    // A blank line before, or a divider would turn the line above into a heading.
    const before = view.state.sliceDoc(line.from, from).trim()
      ? "\n\n"
      : line.number > 1 && view.state.doc.line(line.number - 1).text.trim()
        ? "\n"
        : "";
    marked = before + marked;
  }
  const caret = marked.indexOf("|");
  view.dispatch({
    changes: { from, to, insert: marked.slice(0, caret) + marked.slice(caret + 1) },
    selection: { anchor: from + caret },
    scrollIntoView: true,
    userEvent: "input.complete",
  });
}

const shape = (label: string, what: Format): Command => ({ label, run: (view) => applyFormat(view, what) });
const block = (label: string, marked: string, detail?: string): Command => ({ label, detail, run: (view) => write(view, marked, true) });

/** A reference here and its text at the end of the note, with the next free number. */
function footnote(view: EditorView) {
  const text = view.state.doc.toString();
  let number = 1;
  while (text.includes(`[^${number}]`)) number++;
  const { from, to } = view.state.selection.main;
  const reference = `[^${number}]`;
  const end = `${text.endsWith("\n") ? "\n" : "\n\n"}[^${number}]: `;
  const changes = view.state.changes([
    { from, to, insert: reference },
    { from: text.length, insert: end },
  ]);
  view.dispatch({ changes, selection: { anchor: changes.newLength }, scrollIntoView: true, userEvent: "input.complete" });
}

export const commands: Command[] = [
  shape("Heading 1", "h1"),
  shape("Heading 2", "h2"),
  shape("Heading 3", "h3"),
  shape("Bulleted list", "bullets"),
  shape("Numbered list", "numbers"),
  shape("Task list", "tasks"),
  shape("Table", "table"),
  block("Quote", "> |"),
  block("Code block", "```|\n\n```"),
  block("Divider", "---\n|"),
  { label: "Formula", detail: "in the line", run: (view) => write(view, "$|$") },
  block("Formula block", "$$\n|\n$$"),
  block("Mermaid diagram", "```mermaid\nflowchart TD\n    |\n```"),
  block("PlantUML diagram", "```plantuml\n@startuml\n|\n@enduml\n```"),
  { label: "Footnote", run: footnote },
  {
    label: "Link to a note",
    run: (view) => {
      write(view, "[[|");
      startCompletion(view);
    },
  },
];

export function slashSource(context: CompletionContext): CompletionResult | null {
  const line = context.state.doc.lineAt(context.pos);
  const before = line.text.slice(0, context.pos - line.from);
  // At the start of a line `/` is enough; further on it needs a letter, so that "1 / 2" is left alone.
  const found = /^\s*(?:(?:[-*+]|\d+\.|>)\s+)*\/([\p{L}\p{N}]*)$/u.exec(before) ?? /\s\/([\p{L}][\p{L}\p{N}]*)$/u.exec(before);
  if (!found) return null;
  const typed = found[1]!.toLowerCase();
  const from = context.pos - typed.length - 1;
  if (inCode(context.state, from)) return null;
  const match = (): CompletionResult["options"] => {
    const starts = commands.filter((one) => ` ${one.label.toLowerCase()}`.includes(` ${typed}`));
    return starts.map(({ label, detail, run }) => ({
      label,
      detail,
      apply: (view: EditorView, _: unknown, start: number, end: number) => {
        view.dispatch({ changes: { from: start, to: end }, selection: { anchor: start } });
        run(view);
      },
    }));
  };
  const options = match();
  return options.length ? { from, filter: false, options } : null;
}
