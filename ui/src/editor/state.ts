// One editor state per note, so undo never crosses notes.
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { EditorState, type Extension } from "@codemirror/state";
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

export function noteShelf(extra: Extension = []) {
  const states = new Map<string, EditorState>();
  let current: string | undefined;
  return {
    /** The state for `path`; `leaving` is kept for the note on screen until now. */
    show(path: string, text: string, leaving?: EditorState): EditorState {
      if (current !== undefined && leaving) states.set(current, leaving);
      current = path;
      return states.get(path) ?? createState(text, extra);
    },
  };
}
