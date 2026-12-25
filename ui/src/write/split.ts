// A second view of the same note under the first, to work on two parts at once.
import { defaultKeymap, indentWithTab, redo, undo } from "@codemirror/commands";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { Annotation, EditorState, StateEffect, StateField, Transaction, type Extension, type TransactionSpec } from "@codemirror/state";
import { EditorView, keymap, showPanel, type Panel } from "@codemirror/view";
import { highlighter } from "../editor/decorate";
import { formatKeymap } from "../editor/format";
import { theme } from "../editor/theme";
import { codeSupport } from "./code";
import { tool } from "./tools";

const mirror = Annotation.define<boolean>();

/** The change to make in the other view, or null if there is none to carry. */
export function mirrored(transaction: Transaction): TransactionSpec | null {
  if (!transaction.docChanged || transaction.annotation(mirror)) return null;
  const event = transaction.annotation(Transaction.userEvent);
  return { changes: transaction.changes, annotations: [mirror.of(true), ...(event ? [Transaction.userEvent.of(event)] : [])] };
}

/** The first view keeps the only undo history, and is the one whose text is saved. */
function splitPanel(main: EditorView): Panel {
  const dom = document.createElement("div");
  dom.className = "split-pane";
  const second = new EditorView({
    parent: dom,
    state: EditorState.create({
      doc: main.state.doc,
      selection: main.state.selection,
      extensions: [
        keymap.of([
          { key: "Mod-z", run: () => undo(main) },
          { key: "Mod-y", mac: "Mod-Shift-z", run: () => redo(main) },
          { key: "Mod-Shift-z", run: () => redo(main) },
          { key: "Mod-\\", run: () => (toggle(main), main.focus(), true) },
          ...formatKeymap,
          ...defaultKeymap,
          indentWithTab,
        ]),
        markdown({ base: markdownLanguage }),
        codeSupport,
        highlighter,
        theme,
        EditorView.lineWrapping,
        EditorState.readOnly.of(main.state.readOnly),
        EditorView.contentAttributes.of({ "aria-label": "Second view of the note", spellcheck: "true" }),
      ],
    }),
    dispatchTransactions(transactions, view) {
      view.update(transactions);
      for (const transaction of transactions) {
        const carried = mirrored(transaction);
        if (carried) main.dispatch(carried);
      }
      // The first view may refuse a change, as while the note is renamed: show what it holds.
      if (!view.state.doc.eq(main.state.doc)) {
        view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: main.state.doc }, annotations: mirror.of(true) });
      }
    },
  });
  return {
    dom,
    mount: () => second.dispatch({ effects: EditorView.scrollIntoView(second.state.selection.main.head, { y: "center" }) }),
    update(update) {
      for (const transaction of update.transactions) {
        const carried = mirrored(transaction);
        if (carried) second.dispatch(carried);
      }
    },
    destroy: () => second.destroy(),
  };
}

const setSplit = StateEffect.define<boolean>();

const split = StateField.define<boolean>({
  create: () => false,
  update: (on, transaction) => transaction.effects.reduce((was, effect) => (effect.is(setSplit) ? effect.value : was), on),
  provide: (field) => showPanel.from(field, (on) => (on ? splitPanel : null)),
});

export function toggle(view: EditorView) {
  view.dispatch({ effects: setSplit.of(!view.state.field(split, false)) });
}

export const splitEditing: Extension = [
  split,
  keymap.of([{ key: "Mod-\\", run: (view) => (toggle(view), true) }]),
  tool.of({ label: "Split", title: "Show two parts of this note (Ctrl+\\)", run: toggle }),
];
