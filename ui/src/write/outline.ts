// A table of contents beside the text, made from its headings.
import { ensureSyntaxTree, syntaxTree } from "@codemirror/language";
import type { EditorState, Extension } from "@codemirror/state";
import { EditorView, keymap, ViewPlugin, type ViewUpdate } from "@codemirror/view";
import { frontMatterEnd } from "../editor/decorate";
import { tool } from "./tools";

export type Heading = { rank: number; text: string; from: number };

/** A heading's words as they read, without the marks around them. */
const plain = (line: string) =>
  line
    .replace(/^\s*#{1,6}\s+|\s+#+\s*$/g, "")
    .replace(/\[\[(?:[^\]|]*\|)?([^\]]*)\]\]/g, "$1")
    .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/(\*\*|__|~~|`|\*)/g, "")
    .trim();

export function headings(state: EditorState): Heading[] {
  const found: Heading[] = [];
  const front = frontMatterEnd(state.doc);
  const tree = ensureSyntaxTree(state, state.doc.length, 100) ?? syntaxTree(state);
  tree.iterate({
    enter(node) {
      const rank = /^(?:ATX|Setext)Heading(\d)$/.exec(node.name)?.[1];
      if (!rank || node.from <= front) return;
      found.push({ rank: Number(rank), text: plain(state.doc.lineAt(node.from).text), from: node.from });
    },
  });
  return found;
}

class Outline {
  private button = document.createElement("button");
  private list = document.createElement("nav");
  private tools = document.createElement("div");

  constructor(private view: EditorView) {
    this.button.type = "button";
    this.button.className = "outline-button";
    this.button.textContent = "Contents";
    this.button.title = "Table of contents (Ctrl+Shift+H)";
    this.button.setAttribute("aria-expanded", "false");
    this.button.onclick = () => this.toggle();
    this.list.className = "outline";
    this.list.setAttribute("aria-label", "Table of contents");
    this.list.hidden = true;
    this.list.onkeydown = (event) => {
      if (event.key !== "Escape") return;
      this.toggle();
      this.view.focus();
    };
    // Gone once a heading is chosen or the text is pressed; the button closes it itself.
    this.list.addEventListener("focusout", (event) => {
      const to = event.relatedTarget as Node | null;
      if (!this.list.hidden && to !== this.button && !this.list.contains(to)) this.toggle();
    });
    this.tools.className = "write-tools";
    this.tools.append(this.button);
    for (const { label, title, run } of view.state.facet(tool)) {
      const button = Object.assign(document.createElement("button"), { type: "button", textContent: label, title });
      button.onclick = () => run(this.view);
      this.tools.append(button);
    }
    view.dom.append(this.tools, this.list);
  }

  toggle() {
    this.list.hidden = !this.list.hidden;
    this.button.setAttribute("aria-expanded", String(!this.list.hidden));
    this.draw();
    if (!this.list.hidden) this.list.querySelector("button")?.focus();
  }

  private draw() {
    if (this.list.hidden) return;
    const found = headings(this.view.state);
    const items = found.map(({ rank, text, from }) => {
      const item = document.createElement("button");
      item.type = "button";
      item.textContent = text || "(no title)";
      item.style.paddingInlineStart = `${(rank - 1) * 12 + 8}px`;
      item.onclick = () => {
        this.view.dispatch({ selection: { anchor: from }, effects: EditorView.scrollIntoView(from, { y: "start", yMargin: 24 }) });
        this.view.focus();
      };
      return item;
    });
    this.list.replaceChildren(...(items.length ? items : ["No headings yet. Start a line with # to add one."]));
  }

  update(update: ViewUpdate) {
    if (update.docChanged) this.draw();
  }

  destroy() {
    this.tools.remove();
    this.list.remove();
  }
}

const plugin = ViewPlugin.fromClass(Outline);

export const outline: Extension = [
  plugin,
  keymap.of([{ key: "Mod-Shift-h", run: (view) => (view.plugin(plugin)?.toggle(), true) }]),
];
