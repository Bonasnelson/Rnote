// [[Links]] in the note: where they are, whether they lead somewhere, and following one.
import { syntaxTree } from "@codemirror/language";
import { Prec, StateEffect, StateField, type EditorState, type Extension } from "@codemirror/state";
import { EditorView, keymap, ViewPlugin, type ViewUpdate } from "@codemirror/view";
import type { Counted } from "../../../contract/types/Counted";
import type { Resolved } from "../../../contract/types/Resolved";
import { frontMatterEnd } from "./decorate";

/** `target` is the link as written, without its alias. */
export type Followed = { target: string; embed: boolean };
export type Wikilink = Followed & { from: number; to: number };

/** Whether `pos` is in code or front matter, where a link is only text. */
export function inCode(state: EditorState, pos: number): boolean {
  if (pos <= frontMatterEnd(state.doc)) return true;
  const inner = syntaxTree(state).resolveInner(pos, 1);
  for (let up: typeof inner | null = inner; up; up = up.parent) if (/Code/.test(up.name)) return true;
  return false;
}

/** The links on the lines from `from` to `to`, outside code and front matter. */
export function wikilinks(state: EditorState, from = 0, to = state.doc.length): Wikilink[] {
  const { doc } = state;
  const out: Wikilink[] = [];
  for (let pos = Math.max(from, frontMatterEnd(doc) + 1); pos <= to; ) {
    const line = doc.lineAt(pos);
    for (const match of line.text.matchAll(/\[\[([^[\]\n]+)\]\]/g)) {
      const at = line.from + match.index;
      if (inCode(state, at)) continue;
      // In a table the alias bar is written `\|`.
      const target = match[1]!.split("|")[0]!.replace(/\\$/, "").trim();
      out.push({ from: at, to: at + match[0].length, target, embed: line.text[match.index - 1] === "!" });
    }
    pos = line.to + 1;
  }
  return out;
}

export function linkAt(state: EditorState, pos: number): Wikilink | undefined {
  const line = state.doc.lineAt(pos);
  return wikilinks(state, line.from, line.to).find((link) => link.target && pos >= link.from && pos <= link.to);
}

/** The line, from 1, of the heading with this text. */
export function headingLine(text: string, heading: string): number | undefined {
  const wanted = heading.trim().toLowerCase();
  let fence = false;
  for (const [i, line] of text.split("\n").entries()) {
    if (/^ {0,3}(```|~~~)/.test(line)) fence = !fence;
    const found = !fence && /^ {0,3}#{1,6}[ \t]+(.*?)(?:[ \t]+#+)?[ \t]*$/.exec(line);
    if (found && found[1]!.toLowerCase() === wanted) return i + 1;
  }
}

export const linkAnswers = StateEffect.define<ReadonlyMap<string, Resolved>>();
/** Something changed that may change where links lead. */
export const askAgain = StateEffect.define<null>();

/** By target. A link with no entry is not counted yet. */
export const answers = StateField.define<ReadonlyMap<string, Resolved>>({
  create: () => new Map(),
  update: (known, tr) => tr.effects.reduce((now, effect) => (effect.is(linkAnswers) ? effect.value : now), known),
});

export type Linking = {
  ask: (targets: string[]) => Promise<Counted<Resolved[]>>;
  follow: (link: Followed) => void;
};

/** Where the note's links lead, or nothing if it has none. */
export async function lookUp(state: EditorState, ask: Linking["ask"]) {
  const targets = [...new Set(wikilinks(state).map((link) => link.target))].filter(Boolean);
  if (!targets.length) return;
  // Counting or failed: nothing is known, so every link stays dotted.
  const reply = await ask(targets).catch(() => undefined);
  return new Map((reply?.state === "ready" ? reply.value : []).map((to) => [to.target, to]));
}

/** Follows the link at `pos`; false if there is none. */
export function followAt(state: EditorState, pos: number, follow: Linking["follow"]): boolean {
  const link = linkAt(state, pos);
  if (link) follow({ target: link.target, embed: link.embed });
  return !!link;
}

export function linking({ ask, follow }: Linking): Extension {
  const asking = ViewPlugin.fromClass(
    class {
      timer: ReturnType<typeof setTimeout> | undefined;
      turn = 0;
      constructor(readonly view: EditorView) {
        this.soon(0);
      }
      update(u: ViewUpdate) {
        if (u.docChanged) this.soon(200);
        else if (u.transactions.some((tr) => tr.effects.some((effect) => effect.is(askAgain)))) this.soon(0);
      }
      soon(wait: number) {
        clearTimeout(this.timer);
        this.timer = setTimeout(() => void this.run(), wait);
      }
      async run() {
        const turn = ++this.turn;
        const known = await lookUp(this.view.state, ask);
        // A later question, or another note, may have taken over.
        if (known && turn === this.turn) this.view.dispatch({ effects: linkAnswers.of(known) });
      }
      destroy() {
        clearTimeout(this.timer);
        this.turn++;
      }
    },
  );
  return [
    answers,
    asking,
    // Before the default keymap, where Ctrl+Enter adds a line.
    Prec.high(keymap.of([{ key: "Ctrl-Enter", run: (view) => followAt(view.state, view.state.selection.main.head, follow) }])),
    EditorView.domEventHandlers({
      mousedown(event, view) {
        if (!event.ctrlKey || event.button !== 0 || !(event.target as Element).closest(".cm-wikilink")) return false;
        event.preventDefault();
        return followAt(view.state, view.posAtDOM(event.target as Node), follow);
      },
    }),
  ];
}
