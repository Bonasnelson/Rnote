// The menu of commands typed with `/`.
import { compare } from "./compare";
import { toggle } from "./split";
import { startCompletion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { applyFormat, type Format } from "../editor/format";
import { inCode } from "../editor/links";
import { fromCsv, sorted, tableAt } from "./table";

type Command = { label: string; detail?: string; when?: (state: EditorState, pos: number) => boolean; run: (view: EditorView) => void };

/** Writes `marked` at the caret, leaving it where `|` stands. A block gets lines of its own. */
export function write(view: EditorView, marked: string, block = false, at?: number) {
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
    if (at !== undefined) at += before.length;
  }
  const caret = at ?? marked.indexOf("|");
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

/** A short message over the editor, gone at the next press or after a few seconds. */
function say(view: EditorView, message: string) {
  const note = document.createElement("div");
  note.className = "write-message";
  note.setAttribute("role", "alert");
  note.textContent = message;
  view.dom.append(note);
  setTimeout(() => note.remove(), 6000);
  note.onclick = () => note.remove();
}

/** Asks for a CSV file and writes it where the caret is, as a table. */
function importCsv(view: EditorView) {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".csv,.tsv,text/csv";
  const { doc } = view.state;
  input.onchange = async () => {
    const file = input.files?.[0];
    if (!file) return;
    // Another note may be on screen by the time the file is chosen.
    const found = file.size > 200_000 ? { problem: "The file is larger than 200 KB." } : fromCsv(await file.text());
    if (view.state.doc !== doc) return say(view, "The note changed while the file was chosen. Nothing was added.");
    if ("problem" in found) return say(view, found.problem);
    const line = doc.lineAt(view.state.selection.main.head);
    const below = line.number < doc.lines && doc.line(line.number + 1).text.trim();
    // The caret goes after the table; the bars in it are not the marker.
    write(view, `${found.table}${below ? "\n" : ""}|`, true, found.table.length + (below ? 1 : 0));
    view.focus();
  };
  input.click();
}

const inTable = (state: EditorState, pos: number) => !!tableAt(state, pos);
const sort = (label: string, descending: boolean): Command => ({
  label,
  detail: "by this column",
  when: inTable,
  run: (view) => {
    const spec = sorted(view.state, descending);
    if (spec) view.dispatch(spec);
  },
});

export const commands: Command[] = [
  shape("Heading 1", "h1"),
  shape("Heading 2", "h2"),
  shape("Heading 3", "h3"),
  shape("Bulleted list", "bullets"),
  shape("Numbered list", "numbers"),
  shape("Task list", "tasks"),
  shape("Table", "table"),
  { label: "Table from CSV file", run: importCsv },
  sort("Sort rows A to Z", false),
  sort("Sort rows Z to A", true),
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
  {
    label: "Reusable block from a note",
    detail: "![[Note#Heading]]",
    run: (view) => {
      write(view, "![[|");
      startCompletion(view);
    },
  },
  { label: "Citation", detail: "[@key]", run: (view) => write(view, "[@|]") },
  { label: "Split editor", detail: "Ctrl+\\", run: toggle },
  { label: "Compare with another note or version", run: compare },
];

/** The `/` being typed: where it starts and the letters after it. Null in code and in paths. */
export function slashAt(context: CompletionContext): { from: number; typed: string } | null {
  const line = context.state.doc.lineAt(context.pos);
  const before = line.text.slice(0, context.pos - line.from);
  // At the start of a line `/` is enough; further on it needs a letter, so that "1 / 2" is left alone.
  const found = /^\s*(?:(?:[-*+]|\d+\.|>)\s+)*\/([\p{L}\p{N}]*)$/u.exec(before) ?? /\s\/([\p{L}][\p{L}\p{N}]*)$/u.exec(before);
  if (!found) return null;
  const typed = found[1]!.toLowerCase();
  const from = context.pos - typed.length - 1;
  return inCode(context.state, from) ? null : { from, typed };
}

export function slashSource(context: CompletionContext): CompletionResult | null {
  const slash = slashAt(context);
  if (!slash) return null;
  const { from, typed } = slash;
  const match = (): CompletionResult["options"] => {
    const starts = commands.filter((one) => ` ${one.label.toLowerCase()}`.includes(` ${typed}`) && (one.when?.(context.state, context.pos) ?? true));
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
