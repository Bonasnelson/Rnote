// Find and replace in the note on screen: the matches, their marks, and the changes.
import { isolateHistory } from "@codemirror/commands";
import { SearchQuery } from "@codemirror/search";
import { StateEffect, StateField, type EditorState, type TransactionSpec } from "@codemirror/state";
import { Decoration, EditorView } from "@codemirror/view";

export type Query = { text: string; caseSensitive: boolean };
export type Match = { from: number; to: number };

export const setFind = StateEffect.define<Query | null>();

function matches(state: EditorState, query: Query | null): Match[] {
  if (!query?.text) return [];
  const search = new SearchQuery({ search: query.text, caseSensitive: query.caseSensitive, literal: true });
  const all: Match[] = [];
  const cursor = search.getCursor(state);
  for (let next = cursor.next(); !next.done; next = cursor.next()) all.push({ from: next.value.from, to: next.value.to });
  return all;
}

const mark = Decoration.mark({ class: "cm-find" });
const now = Decoration.mark({ class: "cm-find-now" });

export const finder = StateField.define<{ query: Query | null; found: Match[] }>({
  create: () => ({ query: null, found: [] }),
  update(value, tr) {
    const asked = tr.effects.find((effect) => effect.is(setFind));
    const query = asked ? (asked.value as Query | null) : value.query;
    if (!asked && !tr.docChanged) return value;
    return { query, found: matches(tr.state, query) };
  },
  provide: (field) =>
    EditorView.decorations.compute([field, "selection"], (state) => {
      const { from, to } = state.selection.main;
      return Decoration.set(
        state.field(field).found.map((match) => (match.from === from && match.to === to ? now : mark).range(match.from, match.to)),
      );
    }),
});

export const found = (state: EditorState): Match[] => state.field(finder, false)?.found ?? [];

/** Which match is selected, counted from 0, or -1. */
export function at(state: EditorState): number {
  const { from, to } = state.selection.main;
  return found(state).findIndex((match) => match.from === from && match.to === to);
}

const select = (match: Match) => ({ selection: { anchor: match.from, head: match.to }, scrollIntoView: true });

/** Selects the next or previous match, going round. `here` also takes one starting at the caret. */
export function step(state: EditorState, by: 1 | -1, here = false): TransactionSpec | undefined {
  const all = found(state);
  if (!all.length) return;
  const { from, to } = state.selection.main;
  const next =
    by === 1
      ? (all.find((match) => match.from >= (here ? from : to)) ?? all[0]!)
      : (all.findLast((match) => match.to <= from) ?? all.at(-1)!);
  return select(next);
}

/** Replaces the selected match and moves to the next; with none selected, only moves to one. */
export function replaceOne(state: EditorState, text: string): TransactionSpec | undefined {
  if (state.readOnly) return;
  const match = found(state)[at(state)];
  if (!match) return step(state, 1, true);
  const changes = { from: match.from, to: match.to, insert: text };
  const after = state.update({ changes, selection: { anchor: match.from + text.length } }).state;
  const next = step(after, 1, true);
  return { changes, selection: next?.selection ?? { anchor: match.from + text.length }, scrollIntoView: true };
}

/** One change, so one Ctrl+Z brings every match back. */
export function replaceAll(state: EditorState, text: string): TransactionSpec | undefined {
  const all = found(state);
  if (state.readOnly || !all.length) return;
  return {
    changes: all.map((match) => ({ from: match.from, to: match.to, insert: text })),
    annotations: isolateHistory.of("full"),
  };
}
