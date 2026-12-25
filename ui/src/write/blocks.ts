// Headings, paragraphs, list items, tables and code as blocks: each can be dragged, moved, copied or
// deleted. The note stays plain Markdown; a block is only a run of its lines.
import { ensureSyntaxTree, syntaxTree } from "@codemirror/language";
import type { EditorState, Extension, TransactionSpec } from "@codemirror/state";
import { keymap, ViewPlugin, type EditorView, type ViewUpdate } from "@codemirror/view";
import grip from "@fluentui/svg-icons/icons/re_order_dots_vertical_16_regular.svg?raw";
import { frontMatterEnd } from "../editor/decorate";

export type Block = { from: number; to: number; item: boolean };

export function blocks(state: EditorState): Block[] {
  const { doc } = state;
  const front = frontMatterEnd(doc);
  const tree = ensureSyntaxTree(state, doc.length, 200) ?? syntaxTree(state);
  const found: Block[] = [];
  const add = (from: number, to: number, item: boolean) => {
    found.push({ from: doc.lineAt(from).from, to: doc.lineAt(to).to, item });
  };
  for (let node = tree.topNode.firstChild; node; node = node.nextSibling) {
    if (node.from <= front) continue;
    // A fence or comment that never closes would swallow whatever was moved after it.
    if (node.name === "FencedCode" && node.getChildren("CodeMark").length < 2) continue;
    if (node.name === "CommentBlock" && !doc.sliceString(node.from, node.to).includes("-->")) continue;
    if (node.name === "BulletList" || node.name === "OrderedList") {
      for (const item of node.getChildren("ListItem")) add(item.from, item.to, true);
    } else add(node.from, node.to, false);
  }
  return found;
}

/** The block holding `pos`, or the nearest one above it. */
export function blockAt(list: Block[], pos: number): number {
  let at = 0;
  while (at + 1 < list.length && list[at + 1]!.from <= pos) at++;
  return at;
}

const BLANK = /\n[ \t]*\n/;

/** What goes between two blocks that are now neighbours; `was` is what stood there before. */
function between(a: Block, b: Block, was: string) {
  if (a.item && b.item) return "\n";
  return BLANK.test(was) ? was : "\n\n";
}

/** Only the part of the text that differs, so undo and the file stay as they were elsewhere. */
function change(state: EditorState, from: number, to: number, insert: string) {
  const was = state.sliceDoc(from, to);
  let start = 0;
  while (start < was.length && start < insert.length && was[start] === insert[start]) start++;
  let end = 0;
  while (end < was.length - start && end < insert.length - start && was[was.length - 1 - end] === insert[insert.length - 1 - end]) end++;
  return { from: from + start, to: to - end, insert: insert.slice(start, insert.length - end) };
}

/** Puts block `index` in front of the block now at `to`; `to` may be one past the last. */
export function moved(state: EditorState, index: number, to: number): TransactionSpec | null {
  const list = blocks(state);
  if (!list[index] || to < 0 || to > list.length || to === index || to === index + 1) return null;
  const order = list.map((_, i) => i);
  order.splice(index, 1);
  order.splice(to > index ? to - 1 : to, 0, index);
  const gap = (i: number) => state.sliceDoc(list[i]!.to, list[i + 1]!.from);
  const head = state.selection.main.head;
  const inside = head >= list[index]!.from && head <= list[index]!.to ? head - list[index]!.from : 0;
  let text = "";
  let caret = 0;
  order.forEach((one, place) => {
    if (place) {
      const before = order[place - 1]!;
      text += one === before + 1 ? gap(before) : between(list[before]!, list[one]!, gap(place - 1));
    }
    if (one === index) caret = list[0]!.from + text.length + inside;
    text += state.sliceDoc(list[one]!.from, list[one]!.to);
  });
  return {
    changes: change(state, list[0]!.from, list.at(-1)!.to, text),
    selection: { anchor: caret },
    scrollIntoView: true,
    userEvent: "move.block",
  };
}

export function duplicated(state: EditorState, index: number): TransactionSpec | null {
  const block = blocks(state)[index];
  if (!block) return null;
  const gap = block.item ? "\n" : "\n\n";
  return {
    changes: { from: block.to, insert: gap + state.sliceDoc(block.from, block.to) },
    selection: { anchor: block.to + gap.length },
    scrollIntoView: true,
    userEvent: "input.duplicate",
  };
}

export function removed(state: EditorState, index: number): TransactionSpec | null {
  const list = blocks(state);
  const block = list[index];
  if (!block) return null;
  const previous = list[index - 1];
  const next = list[index + 1];
  let changes: { from: number; to: number; insert?: string };
  if (previous && next) {
    const above = state.sliceDoc(previous.to, block.from);
    const below = state.sliceDoc(block.to, next.from);
    changes = { from: previous.to, to: next.from, insert: between(previous, next, BLANK.test(above) ? above : below) };
  } else if (next) changes = { from: block.from, to: next.from };
  else if (previous) changes = { from: previous.to, to: block.to };
  else changes = { from: block.from, to: block.to };
  return { changes, selection: { anchor: changes.from }, scrollIntoView: true, userEvent: "delete.block" };
}

type Change = (state: EditorState, index: number) => TransactionSpec | null;

const up: Change = (state, index) => moved(state, index, index - 1);
const down: Change = (state, index) => moved(state, index, index + 2);

function apply(view: EditorView, make: Change, index?: number) {
  if (view.state.readOnly) return false;
  const spec = make(view.state, index ?? blockAt(blocks(view.state), view.state.selection.main.head));
  if (spec) view.dispatch(spec);
  return true;
}

const actions: [label: string, keys: string, make: Change][] = [
  ["Move up", "Ctrl+Shift+Up", up],
  ["Move down", "Ctrl+Shift+Down", down],
  ["Duplicate", "Ctrl+Shift+D", duplicated],
  ["Delete block", "", removed],
];

/** The handle in the margin of the block under the pointer or the caret, its menu and its dragging. */
class Handle {
  private button = document.createElement("button");
  private menu = document.createElement("div");
  private line = document.createElement("div");
  private index = 0;
  private drag: { y: number; to: number; moved: boolean } | null = null;

  constructor(private view: EditorView) {
    this.button.type = "button";
    this.button.className = "block-handle";
    this.button.innerHTML = grip;
    this.button.title = "Drag to move, click for more";
    this.button.setAttribute("aria-label", "Block actions");
    this.button.setAttribute("aria-haspopup", "menu");
    this.button.hidden = true;
    this.menu.className = "block-menu";
    this.menu.setAttribute("role", "menu");
    this.menu.hidden = true;
    this.line.className = "block-drop";
    this.line.hidden = true;
    for (const [label, keys, make] of actions) {
      const item = document.createElement("button");
      item.type = "button";
      item.setAttribute("role", "menuitem");
      const hint = document.createElement("span");
      hint.textContent = keys;
      item.append(label, hint);
      item.onclick = () => {
        this.close();
        apply(this.view, make, this.index);
        this.view.focus();
      };
      this.menu.append(item);
    }
    this.button.onpointerdown = (event) => this.grab(event);
    this.button.onpointermove = (event) => this.pull(event);
    this.button.onpointerup = () => this.drop();
    this.button.onpointercancel = () => this.cancel();
    // A press with the pointer is handled above; this is the keyboard's.
    this.button.onclick = (event) => {
      if (event.detail === 0) this.open();
    };
    this.button.onkeydown = this.menu.onkeydown = (event) => this.key(event);
    this.menu.addEventListener("focusout", (event) => {
      if (!this.menu.contains(event.relatedTarget as Node | null) && event.relatedTarget !== this.button) this.close();
    });
    view.dom.append(this.button, this.menu, this.line);
    view.dom.addEventListener("pointermove", this.hover);
    view.scrollDOM.addEventListener("scroll", this.hide);
  }

  private hover = (event: PointerEvent) => {
    if (this.drag || !this.menu.hidden || this.menu.contains(event.target as Node) || event.target === this.button) return;
    this.show(this.view.lineBlockAtHeight(event.clientY - this.view.documentTop).from);
  };

  private hide = () => {
    if (this.drag) return;
    this.button.hidden = true;
    this.close();
  };

  /** Where a block starts and ends on screen, from the top of the editor. */
  private span(block: Block) {
    const offset = this.view.documentTop - this.view.dom.getBoundingClientRect().top;
    return { top: this.view.lineBlockAt(block.from).top + offset, bottom: this.view.lineBlockAt(block.to).bottom + offset };
  }

  private show(pos: number) {
    const list = blocks(this.view.state);
    const block = list[blockAt(list, pos)];
    this.button.hidden = this.view.state.readOnly || !block || pos < block.from || pos > block.to;
    if (this.button.hidden) return;
    this.index = blockAt(list, pos);
    this.view.requestMeasure({
      key: this,
      read: () => ({ top: this.span(block!).top, left: this.view.contentDOM.getBoundingClientRect().left - this.view.dom.getBoundingClientRect().left }),
      write: ({ top, left }) => {
        this.button.style.top = `${top}px`;
        this.button.style.left = `${left}px`;
      },
    });
  }

  private open() {
    const box = this.button;
    this.menu.hidden = false;
    this.menu.style.top = `${box.offsetTop + box.offsetHeight}px`;
    this.menu.style.left = `${box.offsetLeft}px`;
    this.button.setAttribute("aria-expanded", "true");
    this.menu.querySelector("button")?.focus();
  }

  private close() {
    this.menu.hidden = true;
    this.button.setAttribute("aria-expanded", "false");
  }

  private key(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      this.cancel();
      this.close();
      this.view.focus();
    } else if (!this.menu.hidden && (event.key === "ArrowDown" || event.key === "ArrowUp")) {
      event.preventDefault();
      const items = [...this.menu.querySelectorAll("button")];
      const at = items.indexOf(document.activeElement as HTMLButtonElement);
      items[(at + (event.key === "ArrowDown" ? 1 : -1) + items.length) % items.length]!.focus();
    }
  }

  private grab(event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    this.button.setPointerCapture(event.pointerId);
    this.button.focus();
    this.drag = { y: event.clientY, to: this.index, moved: false };
  }

  private pull(event: PointerEvent) {
    const drag = this.drag;
    if (!drag || (!drag.moved && Math.abs(event.clientY - drag.y) < 4)) return;
    drag.moved = true;
    this.close();
    const edges = this.view.scrollDOM.getBoundingClientRect();
    if (event.clientY < edges.top + 48) this.view.scrollDOM.scrollTop -= 16;
    else if (event.clientY > edges.bottom - 72) this.view.scrollDOM.scrollTop += 16;
    const list = blocks(this.view.state);
    const y = event.clientY - this.view.dom.getBoundingClientRect().top;
    const found = list.findIndex((block) => {
      const { top, bottom } = this.span(block);
      return y < (top + bottom) / 2;
    });
    drag.to = found < 0 ? list.length : found;
    const at = list[drag.to] ? this.span(list[drag.to]!).top : this.span(list.at(-1)!).bottom;
    this.line.style.top = `${at}px`;
    this.line.hidden = false;
  }

  private drop() {
    const drag = this.drag;
    this.cancel();
    if (!drag) return;
    if (!drag.moved) return this.menu.hidden ? this.open() : this.close();
    apply(this.view, (state, index) => moved(state, index, drag.to), this.index);
    this.button.hidden = true;
    this.view.focus();
  }

  private cancel() {
    this.drag = null;
    this.line.hidden = true;
  }

  update(update: ViewUpdate) {
    if (update.docChanged) {
      this.cancel();
      this.close();
      this.button.hidden = true;
    }
    if (update.selectionSet && update.view.hasFocus) {
      // Measuring is not allowed while the view is updating.
      queueMicrotask(() => this.button.isConnected && this.show(this.view.state.selection.main.head));
    }
  }

  destroy() {
    this.view.dom.removeEventListener("pointermove", this.hover);
    this.view.scrollDOM.removeEventListener("scroll", this.hide);
    this.button.remove();
    this.menu.remove();
    this.line.remove();
  }
}

export const blockEditing: Extension = [
  ViewPlugin.fromClass(Handle),
  keymap.of([
    { key: "Mod-Shift-ArrowUp", run: (view) => apply(view, up) },
    { key: "Mod-Shift-ArrowDown", run: (view) => apply(view, down) },
    { key: "Mod-Shift-d", run: (view) => apply(view, duplicated) },
  ]),
];
