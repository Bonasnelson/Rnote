// One editor state per note, so undo never crosses notes.
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { EditorState, type Extension, type StateEffect } from "@codemirror/state";
import { EditorView, keymap } from "@codemirror/view";
import { highlighter } from "./decorate";
import { theme } from "./theme";

export function createState(text: string, extra: Extension = []): EditorState {
  return EditorState.create({
    doc: text,
    extensions: [
      history(),
      keymap.of([...defaultKeymap, ...historyKeymap, indentWithTab]),
      markdown({ base: markdownLanguage }),
      EditorView.lineWrapping,
      EditorView.contentAttributes.of({ "aria-label": "Note text" }),
      highlighter,
      theme,
      extra,
    ],
  });
}

/** A note's state, and the effect that puts its scroll position back. */
export type Kept = { state: EditorState; scroll?: StateEffect<unknown> };

/** Still selectable and reachable with the keyboard. */
const locked: Extension = [
  EditorState.readOnly.of(true),
  EditorView.editable.of(false),
  EditorView.contentAttributes.of({ tabindex: "0" }),
];

export function noteShelf(extra: Extension = []) {
  const kept = new Map<string, Kept>();
  let current: string | undefined;
  const create = (text: string, readOnly: boolean) => createState(text, readOnly ? [extra, locked] : extra);
  return {
    /** The note on screen, whose edits the view reports. */
    get current() {
      return current;
    },
    /**
     * What to show for `path`, or nothing if it is on screen already. `leaving` is kept for the
     * note on screen until now; `caret` places the cursor in a note opened for the first time.
     */
    show(path: string, text: string, leaving?: Kept, caret = 0, readOnly = false): Kept | undefined {
      if (path === current) return;
      if (current !== undefined && leaving) kept.set(current, leaving);
      current = path;
      const found = kept.get(path);
      if (found) return found;
      const state = create(text, readOnly);
      const head = Math.min(caret, state.doc.length);
      if (!head) return { state };
      return {
        state: state.update({ selection: { anchor: head } }).state,
        scroll: EditorView.scrollIntoView(head, { y: "center" }),
      };
    },
    /**
     * The note's text was replaced from outside: its undo history goes with the old text.
     * Returns the state to show if the note is on screen.
     */
    reload(path: string, text: string, onscreen: EditorState, readOnly = false): EditorState | undefined {
      kept.delete(path);
      if (path !== current) return;
      const state = create(text, readOnly);
      const anchor = Math.min(onscreen.selection.main.head, state.doc.length);
      return state.update({ selection: { anchor } }).state;
    },
    /** The same note under a new path. */
    rename(from: string, to: string) {
      const found = kept.get(from);
      kept.delete(from);
      if (found) kept.set(to, found);
      if (current === from) current = to;
    },
    /** A closed note starts again from the file. */
    forget(path: string) {
      kept.delete(path);
      if (path === current) current = undefined;
    },
    /** `onscreen` is the state in the view now. */
    caret: (path: string, onscreen: EditorState) =>
      (path === current ? onscreen : kept.get(path)?.state)?.selection.main.head,
  };
}
