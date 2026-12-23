// One editor state per note, so undo never crosses notes.
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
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
      keymap.of([...defaultKeymap, ...historyKeymap]),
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

export function noteShelf(extra: Extension = []) {
  const kept = new Map<string, Kept>();
  let current: string | undefined;
  return {
    /** The note on screen, whose edits the view reports. */
    get current() {
      return current;
    },
    /**
     * What to show for `path`, or nothing if it is on screen already. `leaving` is kept for the
     * note on screen until now; `caret` places the cursor in a note opened for the first time.
     */
    show(path: string, text: string, leaving?: Kept, caret = 0): Kept | undefined {
      if (path === current) return;
      if (current !== undefined && leaving) kept.set(current, leaving);
      current = path;
      const found = kept.get(path);
      if (found) return found;
      const state = createState(text, extra);
      const head = Math.min(caret, state.doc.length);
      if (!head) return { state };
      return {
        state: state.update({ selection: { anchor: head } }).state,
        scroll: EditorView.scrollIntoView(head, { y: "center" }),
      };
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
