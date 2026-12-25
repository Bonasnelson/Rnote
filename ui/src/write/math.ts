// The formula under the caret, shown drawn while it is written.
import { syntaxTree } from "@codemirror/language";
import { StateField, type EditorState, type Extension } from "@codemirror/state";
import { showTooltip, type EditorView, type Tooltip, type TooltipView } from "@codemirror/view";
import { connected } from "./link";

export interface Formula {
  from: number;
  to: number;
  source: string;
  display: boolean;
}

/** Escapes and code spans are taken whole, so a dollar in them opens nothing. */
const PIECE = /\\[\s\S]|(`+)[\s\S]*?\1|\$\$([\s\S]+?)\$\$|\$(?![\s$])((?:\\[\s\S]|[^$\\])*?)(?<![\s\\])\$(?!\d)/g;

export function formulaAt(state: EditorState, pos: number): Formula | null {
  for (let node = syntaxTree(state).resolveInner(pos, -1); node.parent; node = node.parent) {
    if (node.name === "FencedCode" || node.name === "CodeBlock") return null;
  }

  // Only the paragraph round the caret is read.
  const { doc } = state;
  const here = doc.lineAt(pos);
  if (!here.text.trim()) return null;
  let first = here.number;
  let last = here.number;
  while (first > 1 && doc.line(first - 1).text.trim()) first--;
  while (last < doc.lines && doc.line(last + 1).text.trim()) last++;
  const start = doc.line(first).from;

  for (const found of doc.sliceString(start, doc.line(last).to).matchAll(PIECE)) {
    const source = found[2] ?? found[3];
    if (source === undefined) continue;
    const from = start + found.index;
    const to = from + found[0].length;
    if (pos > from && pos < to) return { from, to, source, display: found[2] !== undefined };
  }
  return null;
}

/** One function for every formula, so the popup stays and only its drawing changes. */
function popup(view: EditorView): TooltipView {
  const dom = document.createElement("div");
  dom.className = "formula-popup";
  let shown = "";
  let asked = 0;
  async function show(state: EditorState) {
    const formula = formulaAt(state, state.selection.main.head);
    if (!formula) return;
    const text = formula.display ? `$$${formula.source}$$` : `$${formula.source}$`;
    if (text === shown) return;
    shown = text;
    const mine = ++asked;
    const html = await connected()?.call("render", { path: "formula.md", text }).catch(() => undefined);
    if (mine !== asked || html === undefined) return;
    // The engine's own HTML, which shows anything written as HTML as text.
    dom.innerHTML = html;
    view.requestMeasure();
  }
  void show(view.state);
  return { dom, update: (update) => void show(update.state) };
}

function tooltipFor(state: EditorState): Tooltip | null {
  const range = state.selection.main;
  const formula = range.empty ? formulaAt(state, range.head) : null;
  return formula && { pos: formula.from, above: true, create: popup };
}

export const formulaPopup: Extension = StateField.define<Tooltip | null>({
  create: tooltipFor,
  update: (value, transaction) => (transaction.docChanged || transaction.selection ? tooltipFor(transaction.state) : value),
  provide: (field) => showTooltip.from(field),
});
