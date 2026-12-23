// The note column: DESIGN.md typography, marks hanging left of the text edge.
import { EditorView } from "@codemirror/view";

const code = { fontFamily: "var(--font-code)", fontSize: "0.833em" };
const block = {
  ...code,
  // A solid panel behind the text column only, a little wider than the text.
  background: "linear-gradient(var(--panel), var(--panel)) no-repeat",
  backgroundPosition: "calc(var(--gutter) - var(--sm)) 0",
  backgroundSize: "calc(100% - 2 * var(--gutter) + 2 * var(--sm)) 100%",
};

export const theme = EditorView.theme({
  "&": { height: "100%", fontSize: "calc(18px * var(--zoom, 1))" },
  "&.cm-focused": { outline: "none" },
  ".cm-scroller": { fontFamily: "var(--font-note)", lineHeight: "1.6" },
  ".cm-content": {
    "--gutter": "calc(64px * var(--zoom, 1))",
    maxWidth: "calc(748px * var(--zoom, 1))",
    margin: "0 auto",
    padding: "var(--xl) 0",
    caretColor: "var(--accent)",
  },
  ".cm-line": { padding: "0 var(--gutter)" },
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
  ".cm-h1": { fontSize: "calc(31px * var(--zoom, 1))", fontWeight: "650", lineHeight: "1.25" },
  ".cm-h2": { fontSize: "calc(21px * var(--zoom, 1))", fontWeight: "650", lineHeight: "1.3" },
  ".cm-h3": { fontWeight: "650" },
  ".cm-strong": { fontWeight: "700" },
  ".cm-em": { fontStyle: "italic" },
  ".cm-strike": { textDecoration: "line-through" },
  ".cm-code": code,
  ".cm-codeblock": block,
  ".cm-table": block,
  ".cm-front": { ...code, color: "var(--muted)" },
  ".cm-link, .cm-wikilink": { color: "var(--accent)", textDecoration: "underline" },
  // Dotted: whether the target exists is not counted yet.
  ".cm-wikilink": { textDecorationStyle: "dotted" },
});
