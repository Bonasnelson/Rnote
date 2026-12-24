// The note column: DESIGN.md typography, marks hanging left of the text edge.
import { EditorView } from "@codemirror/view";

const code = { fontFamily: "var(--font-code)", fontSize: "0.833em" };
/** In step with the text and its zoom. */
const px = (size: number) => `calc(${size}px * var(--zoom, 1))`;
/** The room for the text of a table's cells, and what is left once each column has its least width. */
const [room, left] = ["(100% - var(--bars) * 1ch)", "(100% - (var(--bars) + var(--floors)) * 1ch)"];
/** A cell is as wide as the widest in its column. Without the room for that, the columns share what there is (decorate.ts). */
const cell = `calc(min(var(--width) * 1ch, var(--floor) * min(1ch, ${room} / var(--floors)) + max(0px, ${left}) * var(--share)) + (0.25 - var(--lead)) * 1ch)`;
const drawn = { content: '""', position: "absolute" };

export const theme = EditorView.theme({
  "&": { height: "100%", fontSize: px(18) },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": {
    fontFamily: "var(--font-note)",
    fontWeight: "400",
    lineHeight: "1.6",
    // The text fades out where it is cut off, but the scrollbar does not.
    mask: "linear-gradient(transparent, black var(--above, 0px), black calc(100% - var(--xxl)), transparent), linear-gradient(black, black) right / var(--md) 100% no-repeat",
  },
  ".cm-content": {
    "--gutter": px(72),
    padding: "var(--md) 0 96px",
    caretColor: "var(--accent)",
  },
  // As high as a line of text even if nothing in it is drawn.
  ".cm-line": { minHeight: "1lh", padding: "0 var(--gutter)" },
  ".cm-nest": {
    paddingLeft: "calc(var(--gutter) + var(--depth) * 1.5em)",
    textIndent: "calc(var(--depth) * -1.5em)",
  },
  ".cm-indent": { display: "inline-block", width: "calc(var(--depth) * 1.5em)", textIndent: "0", whiteSpace: "pre" },
  ".cm-hang": {
    display: "inline-block",
    width: "var(--gutter)",
    marginLeft: "calc(-1 * var(--gutter))",
    textAlign: "right",
    textIndent: "0",
    whiteSpace: "pre",
    color: "var(--muted)",
    fontWeight: "400",
  },
  ".cm-mark": { color: "var(--muted)" },
  ".cm-h1": { fontSize: px(31), fontWeight: "700", lineHeight: "1.25" },
  ".cm-h2": { fontSize: px(21), fontWeight: "700", lineHeight: "1.3" },
  ".cm-h3": { fontWeight: "700" },
  ".cm-strong": { fontWeight: "700" },
  ".cm-em": { fontStyle: "italic" },
  ".cm-strike": { textDecoration: "line-through" },
  ".cm-code": { ...code, padding: "0.1em 0.3em", borderRadius: "var(--xs)", background: "var(--panel)", boxDecorationBreak: "clone" },
  ".cm-codeblock, .cm-table": { ...code, position: "relative" },
  // A solid panel behind the text column only, a little wider than the text.
  ".cm-codeblock::before, .cm-table::before": { ...drawn, inset: "0 calc(var(--gutter) - var(--md))", zIndex: "-1", background: "var(--panel)" },
  ".cm-first::before": { borderTopLeftRadius: "var(--radius-sm)", borderTopRightRadius: "var(--radius-sm)" },
  ".cm-last::before": { borderBottomLeftRadius: "var(--radius-sm)", borderBottomRightRadius: "var(--radius-sm)" },
  // The lines between its columns meet from row to row, and end with the panel.
  ".cm-table": { overflow: "clip" },
  ".cm-table.cm-first": { paddingTop: "var(--sm)" },
  ".cm-table.cm-last": { paddingBottom: "var(--sm)" },
  // Its columns line up by their characters.
  ".cm-cell": { display: "inline-block", width: cell, textIndent: "0", verticalAlign: "top" },
  ".cm-empty": { marginLeft: cell },
  ".cm-table .cm-code": { padding: "0", fontSize: "inherit", background: "none" },
  ".cm-gap": { color: "transparent" },
  // As high as its row, which cuts it off.
  ".cm-bar": { position: "relative" },
  ".cm-bar::after": { ...drawn, inset: "-100vh auto -100vh 50%", width: "1px", background: "var(--border)" },
  ".cm-front": { ...code, color: "var(--muted)" },
  ".cm-quote": { color: "var(--muted)" },
  ".cm-quoted, .cm-hr": { position: "relative" },
  ".cm-quoted::before": {
    ...drawn,
    content: '"\\201C" / ""',
    left: "0",
    width: "calc(var(--gutter) - var(--sm))",
    color: "var(--edge)",
    fontSize: px(31),
    lineHeight: "1.25",
    textAlign: "right",
  },
  ".cm-hr::after": { ...drawn, inset: "50% var(--gutter) auto", height: "1px", background: "var(--border)" },
  ".cm-rule::after": { ...drawn, inset: "50% calc(var(--gutter) - var(--md)) auto", height: "1px", background: "var(--border)" },
  // Beside each mark that is not drawn. As part of the text it would let a line break there.
  ".cm-widgetBuffer": { position: "absolute" },
  ".cm-picture": { marginRight: "var(--xs)", color: "var(--muted)" },
  ".cm-table .cm-picture": { display: "inline-block", width: "2ch", margin: "0" },
  ".cm-picture svg": { width: "1em", height: "1em", fill: "currentColor", verticalAlign: "-0.15em" },

  // The box of a task: 18px, and 24px or more for the mouse.
  ".cm-task": { display: "inline-block", position: "relative", width: "1em", height: "1em", marginRight: "0.5em", verticalAlign: "-0.15em", cursor: "pointer" },
  ".cm-task::before, .cm-task::after": { ...drawn, inset: "0", borderRadius: "0.3em" },
  ".cm-task::before": { boxShadow: "inset 0 0 0 1.5px var(--edge)", transition: "box-shadow var(--fast) ease-out" },
  ".cm-task::after": { background: "var(--muted)", transform: "scale(0)", opacity: "0", transition: "transform var(--base) var(--spring), opacity var(--fast) ease-out" },
  ".cm-task svg": {
    position: "absolute",
    inset: "0",
    zIndex: "1",
    fill: "none",
    stroke: "var(--surface)",
    strokeWidth: "2",
    strokeLinecap: "round",
    strokeLinejoin: "round",
    clipPath: "inset(0 100% 0 0)",
    transition: "clip-path var(--fast) ease-out",
  },
  ".cm-task:hover::before": { boxShadow: "inset 0 0 0 1.5px var(--text)" },
  ".cm-task:active": { transform: "scale(0.9)" },
  ".cm-task[aria-checked=true]::after": { transform: "none", opacity: "1" },
  // The tick draws itself once its box is filled.
  ".cm-task[aria-checked=true] svg": { clipPath: "inset(0)", transition: "clip-path var(--base) ease-out var(--fast)" },
  ".cm-task[aria-disabled=true]": { cursor: "default" },
  ".cm-task[aria-disabled=true]:active": { transform: "none" },
  ".cm-task[aria-disabled=true]:hover::before": { boxShadow: "inset 0 0 0 1.5px var(--edge)" },
  ".cm-done": { color: "var(--muted)", textDecoration: "line-through" },
  ".cm-ticked": { animation: "cm-strike-through var(--slow) ease-out var(--base) backwards" },
  "@keyframes cm-strike-through": { from: { color: "var(--text)", textDecorationColor: "transparent" } },
  ".cm-link, .cm-wikilink": { color: "var(--accent)", textDecoration: "underline" },
  // Dotted: whether the target exists is not counted yet.
  ".cm-wikilink": { textDecorationStyle: "dotted" },
  ".cm-found": { textDecorationStyle: "solid" },
  ".cm-missing": { textDecorationStyle: "dashed" },
  ".cm-find": { outline: "1px solid var(--edge)" },
  ".cm-find-now": { outline: "2px solid var(--accent)", background: "var(--wash)" },
  // The list of notes after `[[`. The two classes outrank the editor's own colours.
  ".cm-tooltip.cm-tooltip-autocomplete": {
    overflow: "hidden",
    border: "1px solid var(--border)",
    borderRadius: "var(--radius-md)",
    background: "var(--surface)",
    color: "var(--text)",
    boxShadow: "var(--shadow)",
  },
  ".cm-tooltip.cm-tooltip-autocomplete > ul": { fontFamily: "var(--font-ui)", maxWidth: "90vw" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li": { display: "flex", justifyContent: "space-between", alignItems: "center", gap: "var(--md)", minHeight: "28px", padding: "0 var(--md)" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li[aria-selected]": { background: "var(--wash)", color: "var(--text)", outline: "2px solid var(--accent)", outlineOffset: "-2px" },
  ".cm-tooltip.cm-tooltip-autocomplete > ul > li.cm-nomatch": { whiteSpace: "normal", color: "var(--muted)" },
  ".cm-completionLabel": { overflow: "hidden", textOverflow: "ellipsis" },
  ".cm-completionDetail": { margin: "0", color: "var(--muted)", fontStyle: "normal" },
});
