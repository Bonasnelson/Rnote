// The small buttons over the top corner of the text.
import { Facet } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";

export type Tool = { label: string; title: string; run: (view: EditorView) => void };

export const tool = Facet.define<Tool>();
