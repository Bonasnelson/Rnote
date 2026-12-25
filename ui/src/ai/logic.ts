// What an answer of the model changes in a note. No DOM.
import type { EditorState, Text, TransactionSpec } from "@codemirror/state";
import { isolateHistory } from "@codemirror/commands";

/** A selection as it was when the model was asked. */
export type Taken = { at: string; doc: Text; from: number; to: number; text: string };

/** Puts `text` in place of the selection or below its last line; null if the note changed meanwhile. */
export function changeFor(state: EditorState, taken: Taken, text: string, how: "replace" | "below"): TransactionSpec | null {
  if (!state.doc.eq(taken.doc)) return null;
  const end = state.doc.lineAt(taken.to).to;
  const changes = how === "replace" ? { from: taken.from, to: taken.to, insert: text } : { from: end, insert: `\n\n${text}` };
  return { changes, annotations: isolateHistory.of("full") };
}

export function linkAtEnd(state: EditorState, target: string): TransactionSpec {
  const end = state.doc.length;
  const gap = end && state.doc.sliceString(end - 1) !== "\n" ? "\n" : "";
  return { changes: { from: end, insert: `${gap}[[${target}]]\n` }, annotations: isolateHistory.of("full") };
}
