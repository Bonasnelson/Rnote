// Which lines show their Markdown marks: those the caret or a selection touches.
import { EditorSelection, StateEffect, StateField, type EditorState, type Extension } from "@codemirror/state";
import { EditorView } from "@codemirror/view";

type Span = { from: number; to: number };
type Attention = {
  /** The caret is on screen. Another window in front does not take it away. */
  focused: boolean;
  /** A mouse button is down: what is under it must not move until it comes up. */
  pressed: boolean;
  lines: readonly Span[];
};

export const attend = StateEffect.define<{ focused?: boolean; pressed?: boolean }>();

/** A read-only note has no caret to see, but what is selected in it does show its source. */
function touched(state: EditorState, focused: boolean): Span[] {
  const lineAt = (pos: number) => state.doc.lineAt(pos);
  return state.selection.ranges
    .filter((range) => !range.empty || (focused && !state.readOnly))
    .map((range) => ({ from: lineAt(range.from).from, to: lineAt(range.to).to }));
}

const same = (a: readonly Span[], b: readonly Span[]) =>
  a.length === b.length && a.every((span, i) => span.from === b[i]!.from && span.to === b[i]!.to);

export const attention = StateField.define<Attention>({
  create: (state) => ({ focused: false, pressed: false, lines: touched(state, false) }),
  update(was, tr) {
    let { focused, pressed } = was;
    for (const effect of tr.effects) if (effect.is(attend)) ({ focused = focused, pressed = pressed } = effect.value);
    if (tr.docChanged) pressed = false;
    const next = pressed ? was.lines : touched(tr.state, focused);
    const lines = same(was.lines, next) ? was.lines : next;
    return focused === was.focused && pressed === was.pressed && lines === was.lines ? was : { focused, pressed, lines };
  },
});

/** Whether any line from `from` to `to` shows its marks. */
export const isShown = (state: EditorState, from: number, to: number) =>
  state.field(attention).lines.some((line) => line.from <= to && line.to >= from);

const press = EditorView.domEventHandlers({
  mousedown(event, view) {
    if (event.button !== 0) return;
    view.dispatch({ effects: attend.of({ pressed: true }) });
    const release = () => {
      window.removeEventListener("mouseup", release);
      window.removeEventListener("dragstart", release);
      view.dispatch({ effects: attend.of({ pressed: false }) });
    };
    window.addEventListener("mouseup", release);
    // Dragging text away has no mouseup.
    window.addEventListener("dragstart", release);
  },
});

/**
 * A second or third press selects the word or line where the first one put the caret: that line
 * shows its marks by now, so another word may be under the mouse.
 */
const pressAgain = EditorView.mouseSelectionStyle.of((view, event) => {
  if (event.button !== 0 || event.detail < 2 || event.shiftKey || event.ctrlKey || event.altKey) return null;
  const around = (pos: number) => {
    if (event.detail === 2) return view.state.wordAt(pos);
    const line = view.state.doc.lineAt(pos);
    return EditorSelection.range(line.from, Math.min(line.to + 1, view.state.doc.length));
  };
  let start = around(view.state.selection.main.from);
  if (!start) return null;
  return {
    update(u) {
      if (u.docChanged) start = start!.map(u.changes);
    },
    get(now) {
      const still = Math.hypot(now.clientX - event.clientX, now.clientY - event.clientY) < 4;
      const end = still ? null : around(view.posAtCoords({ x: now.clientX, y: now.clientY }, false));
      if (!end) return EditorSelection.create([start!]);
      return end.from < start!.from ? EditorSelection.single(start!.to, end.from) : EditorSelection.single(start!.from, Math.max(start!.to, end.to));
    },
  };
});

export const showing: Extension = [
  attention,
  // The document keeps the focus, but loses it to another window.
  EditorView.focusChangeEffect.of((_, focusing) => (focusing || document.hasFocus() ? attend.of({ focused: focusing }) : null)),
  press,
  pressAgain,
];
