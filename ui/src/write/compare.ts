// This note beside another one, or beside an earlier version of itself.
import { Text, EditorState, Facet, type Extension } from "@codemirror/state";
import { Chunk, MergeView } from "@codemirror/merge";
import { EditorView, lineNumbers } from "@codemirror/view";
import { reason } from "../files/problems";
import { connected } from "./link";
import { tool } from "./tools";

/** Answers the path of the note in the view, so that renaming it is followed. */
export const notePath = Facet.define<() => string | undefined, () => string | undefined>({
  combine: (values) => values[0] ?? (() => undefined),
});

export type Choice = { kind: "version" | "note"; key: string; label: string };

/** What the note at `path` can be set beside. */
export function choices(path: string | undefined, notes: string[], versions: { id: string; keptAt: number }[]): Choice[] {
  const when = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
  return [
    ...[...versions]
      .sort((a, b) => b.keptAt - a.keptAt)
      .map((one): Choice => ({ kind: "version", key: one.id, label: `Version of ${when.format(one.keptAt)}` })),
    ...notes.filter((other) => other !== path).map((other): Choice => ({ kind: "note", key: other, label: other.replace(/\.md$/i, "") })),
  ];
}

const lines = (text: string) => Text.of(text.split("\n"));

export function summary(before: string, after: string): string {
  const count = Chunk.build(lines(before), lines(after)).length;
  if (!count) return "The two are the same.";
  return count === 1 ? "1 place differs." : `${count} places differ.`;
}

const shown: Extension = [
  lineNumbers(),
  EditorView.lineWrapping,
  EditorState.readOnly.of(true),
  EditorView.editable.of(false),
  EditorView.contentAttributes.of({ tabindex: "0" }),
];

async function open(view: EditorView) {
  const engine = connected();
  if (!engine) return;
  const path = view.state.facet(notePath)();
  const mine = view.state.doc.toString();

  const dialog = document.createElement("dialog");
  dialog.className = "compare";
  dialog.setAttribute("aria-label", "Compare");
  const bar = document.createElement("div");
  const label = document.createElement("label");
  const select = document.createElement("select");
  label.append("Compare with ", select);
  const marks = document.createElement("label");
  const highlight = Object.assign(document.createElement("input"), { type: "checkbox", checked: true });
  marks.append(highlight, " Highlight differences");
  const status = document.createElement("span");
  status.setAttribute("role", "status");
  const close = Object.assign(document.createElement("button"), { type: "button", textContent: "Close" });
  bar.append(label, marks, status, close);
  const body = document.createElement("div");
  body.className = "compare-body";
  dialog.append(bar, body);

  let merge: MergeView | null = null;
  let asked = 0;
  dialog.addEventListener("close", () => {
    asked++;
    merge?.destroy();
    dialog.remove();
    view.focus();
  });
  close.onclick = () => dialog.close();
  highlight.onchange = () => dialog.classList.toggle("plain", !highlight.checked);
  document.body.append(dialog);
  dialog.showModal();

  let offered: Choice[] = [];
  async function show() {
    const choice = offered[select.selectedIndex];
    if (!choice) return;
    const now = ++asked;
    try {
      const other =
        choice.kind === "version"
          ? (await engine!.call("read_history", { path: path!, id: choice.key })).text
          : (await engine!.call("read_note", { path: choice.key })).text;
      if (now !== asked) return;
      merge?.destroy();
      merge = new MergeView({ parent: body, a: { doc: other, extensions: shown }, b: { doc: mine, extensions: shown } });
      status.textContent = `Left: ${choice.label}. Right: this note. ${summary(other, mine)}`;
    } catch (error) {
      if (now === asked) status.textContent = `Can't show it. ${reason(error)}`;
    }
  }
  select.onchange = () => void show();

  try {
    const [notes, versions] = await Promise.all([engine.call("note_names", {}), path ? engine.call("history", { path }) : []]);
    offered = choices(path, notes.map((note) => note.path), versions);
    select.replaceChildren(...offered.map((one) => new Option(one.label)));
    if (offered.length) await show();
    else status.textContent = "There is no other note or earlier version yet.";
  } catch (error) {
    status.textContent = `Can't list the notes. ${reason(error)}`;
  }
}

export const comparing: Extension = tool.of({ label: "Compare", title: "Compare with another note or an earlier version", run: (view) => void open(view) });

export const compare = (view: EditorView) => void open(view);
