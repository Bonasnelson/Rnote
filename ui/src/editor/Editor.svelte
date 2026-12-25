<script lang="ts">
  import { changeFor, linkAtEnd, type Taken } from "../ai/logic";
  import { completionStatus } from "@codemirror/autocomplete";
import { isolateHistory, redo, undo } from "@codemirror/commands";
  import { EditorState, type Text } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { onMount, tick, untrack } from "svelte";
  import type { Counted } from "../../../contract/types/Counted";
  import type { Resolved } from "../../../contract/types/Resolved";
  import type { Targets } from "./complete";
import Find from "./Find.svelte";
import { finder, setFind, type Query } from "./find";
  import { applyFormat, type Format } from "./format";
  import { askAgain, headingLine, linking, wikilinks, type Followed } from "./links";
  import { attend } from "./shown";
  import { noteShelf } from "./state";
  import { readTags } from "../engine/tags";
  import { base, out, time } from "../theme/motion";
  import { pictureIn } from "./picture";
  import { writing } from "../write";
  import { completions } from "../write/completions";
  import { addTag, removeTag } from "./tags";
  import { zoomed } from "./zoom";

  // No path while there is nothing to show: the view keeps the last note until there is.
  let { path, text = "", caret = 0, readOnly = false, zoom = 1, onzoom, onedit, resolve, onfollow, linked, targets, ontags, waits, onpicture }: {
    path?: string;
    text?: string;
    caret?: number;
    readOnly?: boolean;
    zoom?: number;
    onzoom: (zoom: number) => void;
    onedit: (path: string, text: { toString(): string }) => void;
    /** Where links written in the note at `path` lead. */
    resolve: (path: string, targets: string[]) => Promise<Counted<Resolved[]>>;
    onfollow: (link: Followed) => void;
    /** Changes when a link may lead somewhere else than it did. */
    linked: number;
    /** The notes a link written in the note at `path` can point to. */
    targets: (path: string) => Promise<Targets>;
    /** The tags written in the note on screen, after every change of its text. */
    ontags: (found: { tags: string[]; editable: boolean }) => void;
    /** True while the note at `path` is being renamed or deleted: typing in it waits. */
    waits: (path: string) => boolean;
    /** Saves a pasted picture and answers its path from the top folder, or null when it was refused. */
    onpicture: (picture: File) => Promise<string | null>;
  } = $props();

  // Only the front matter is read, and that is looked for in the first 200 lines.
  const report = (doc: Text) => ontags(readTags(doc.sliceString(0, doc.line(Math.min(doc.lines, 200)).to)));

  let finding = $state<"find" | "replace">();
  let query = $state.raw<Query>({ text: "", caseSensitive: false });
  /** Counts what the find bar has to look at again. */
  let seen = $state(0);
  let findBar = $state<Find>();

  const shelf = noteShelf([
    finder,
    EditorState.changeFilter.of(() => !waits(shelf.current!)),
    EditorView.updateListener.of((update) => {
      if (finding && (update.docChanged || update.selectionSet || update.transactions.some((tr) => tr.effects.some((effect) => effect.is(setFind))))) seen++;
      if (!update.docChanged || shelf.current === undefined) return;
      onedit(shelf.current, update.state.doc);
      report(update.state.doc);
    }),
    EditorView.domEventHandlers({
      paste(event, view) {
        const picture = pictureIn(event.clipboardData);
        if (!picture || view.state.readOnly) return false;
        event.preventDefault();
        void insert(shelf.current!, picture);
        return true;
      },
    }),
    linking({ ask: (links) => resolve(shelf.current!, links), follow: (link) => onfollow(link) }),
    completions(() => targets(shelf.current!)),
    writing,
  ]);
  let host: HTMLElement;
  /** How far the text is scrolled: it fades out at the top only once it is. */
  let scrolled = $state(0);
  let view = $state.raw<EditorView>();

  onMount(() => {
    const created = new EditorView({ parent: host });
    view = created;
    return () => created.destroy();
  });

  $effect(() => {
    const at = path;
    if (!view || at === undefined) return;
    // A new `text` for the same note is not a switch; reloading arrives with outside changes.
    untrack(() => {
      const leaving = { state: view!.state, scroll: view!.scrollSnapshot() };
      const next = shelf.show(at, text, leaving, caret, readOnly);
      if (!next) return;
      put(next.state);
      report(next.state.doc);
      if (next.scroll) view!.dispatch({ effects: next.scroll });
    });
  });

  $effect(() => {
    void zoom;
    view?.requestMeasure();
  });

  $effect(() => {
    void linked;
    untrack(() => view?.dispatch({ effects: askAgain.of(null) }));
  });

  async function insert(at: string, picture: File) {
    const saved = await onpicture(picture);
    // shortcut: a tab switch during the save leaves the file without a link; carry it over if saves get slow.
    if (saved !== null) insertAt(at, `![](${saved})`);
  }

  /** Puts `text` at the caret of the note at `at`, on lines of its own if `apart`; false if it cannot be written there now. */
  export function insertAt(at: string, text: string, apart = false) {
    if (!view || readOnly || shelf.current !== at) return false;
    const { from } = view.state.selection.main;
    if (apart) text = `${from > view.state.doc.lineAt(from).from ? "\n" : ""}${text}\n`;
    view.dispatch(view.state.replaceSelection(text), { userEvent: "input.paste", scrollIntoView: true });
    // Under a dialog the page still holds the old caret, and would hand it back when the dialog closes.
    if (!view.hasFocus) getSelection()?.removeAllRanges();
    return true;
  }

  export const focus = () => view?.focus();

  /** Marks the matches of the query, or none while the find bar is closed. */
  const refind = () => view?.dispatch({ effects: setFind.of(finding ? query : null) });

  /** Shows another state, which may have been kept with other matches and another focus. */
  function put(state: EditorState) {
    view!.setState(state);
    view!.dispatch({ effects: attend.of({ focused: view!.hasFocus, pressed: false }) });
    refind();
  }

  let gliding: Animation | undefined;
  /** The text glides to its new place when the find bar comes, grows or goes. */
  async function glide(change: () => void) {
    const top = () => host.getBoundingClientRect().top;
    const before = top();
    change();
    await tick();
    gliding?.cancel();
    const by = before - top();
    if (by) gliding = host.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], { duration: time(base), easing: out });
  }

  export async function openFind(replace: boolean) {
    if (!view) return;
    const { from, to } = view.state.selection.main;
    const selected = view.state.sliceDoc(from, to);
    if (selected && !selected.includes("\n")) query = { ...query, text: selected };
    await glide(() => (finding = replace ? "replace" : "find"));
    refind();
    findBar?.focus();
  }

  function closeFind() {
    void glide(() => (finding = undefined));
    refind();
    view?.focus();
  }

  /** Esc in the note closes the find bar, unless the list of links has it first. */
  function escape(event: KeyboardEvent) {
    if (!finding || !view || event.key !== "Escape" || view.composing || completionStatus(view.state)) return;
    event.preventDefault();
    event.stopPropagation();
    closeFind();
  }
  /** Puts the caret on `line`, counted from 1, at the top of the view. */
  export function goToLine(line: number) {
    if (!view) return;
    const at = view.state.doc.line(Math.max(1, Math.min(line, view.state.doc.lines))).from;
    view.dispatch({ selection: { anchor: at }, effects: EditorView.scrollIntoView(at, { y: "start" }) });
    view.focus();
  }
  /** Whether the note on screen only embeds `target`, which never makes a note. */
  export function onlyEmbedded(target: string) {
    const found = view ? wikilinks(view.state).filter((link) => link.target === target) : [];
    return found.length > 0 && found.every((link) => link.embed);
  }
  /** False if the note has no such heading; it is then shown from the top. */
  export function goToHeading(heading: string) {
    const line = view && headingLine(view.state.doc.toString(), heading);
    goToLine(line ?? 1);
    return line !== undefined;
  }
  /** An input method is still putting a character together. */
  export const composing = () => view?.composing ?? false;
  export const forget = (at: string) => shelf.forget(at);
  export const caretOf = (at: string) => view && shelf.caret(at, view.state);
  /** Another program changed the note: show the new text, with no undo back to the old. */
  export function reload(at: string, next: string, locked: boolean) {
    if (!view) return;
    const state = shelf.reload(at, next, view.state, locked);
    if (!state) return;
    const scroll = view.scrollSnapshot();
    put(state);
    view.dispatch({ effects: scroll });
    report(state.doc);
  }
  /** Replaces the text on screen so that one undo brings the old text back. */
  export function replace(next: string) {
    view?.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: next },
      annotations: isolateHistory.of("full"),
    });
  }
  export const undoEdit = () => view && undo(view);
  export const redoEdit = () => view && redo(view);
  export const format = (what: Format) => {
    if (!view || view.composing) return;
    applyFormat(view, what);
    view.focus();
  };
  /** What is selected now, to be changed later if the note has not changed by then. */
  export function take(): Taken | undefined {
    if (!view || shelf.current === undefined) return;
    const { from, to } = view.state.selection.main;
    return { at: shelf.current, doc: view.state.doc, from, to, text: view.state.sliceDoc(from, to) };
  }
  export function applyAnswer(taken: Taken, text: string, how: "replace" | "below") {
    if (!view || readOnly || shelf.current !== taken.at) return false;
    const spec = changeFor(view.state, taken, text, how);
    if (spec) view.dispatch(spec);
    return !!spec;
  }
  export function addLink(at: string, target: string) {
    if (!view || readOnly || shelf.current !== at) return false;
    view.dispatch(linkAtEnd(view.state, target));
    return true;
  }
  export function tag(how: "add" | "remove", name: string) {
    const spec = view && (how === "add" ? addTag : removeTag)(view.state, name);
    if (spec) view!.dispatch(spec);
    // Where one Ctrl+Z takes it back.
    view?.focus();
    return !!spec;
  }
  export const rename = (from: string, to: string) => shelf.rename(from, to);
  export const zoomBy = (how: "in" | "out" | "reset") => onzoom(zoomed(zoom, how));

  function onkeydown(event: KeyboardEvent) {
    if (!event.ctrlKey || event.altKey) return;
    const how = { "+": "in", "=": "in", "-": "out", "0": "reset" }[event.key] as "in" | "out" | "reset" | undefined;
    if (!how) return;
    event.preventDefault();
    zoomBy(how);
  }
</script>

<svelte:window {onkeydown} />

<div class={["editor", { finding }]}>
  {#if finding && view}
    <Find
      bind:this={findBar}
      {view}
      {seen}
      {query}
      replacing={finding === "replace" && !readOnly}
      onquery={(next) => {
        query = next;
        refind();
      }}
      onclose={closeFind}
    />
  {/if}
  <!-- svelte-ignore a11y_no_static_element_interactions (only Esc, for the find bar above) -->
  <div
    class="host"
    style:--zoom={zoom}
    style:--above="min({scrolled}px, var(--lg))"
    bind:this={host}
    onkeydowncapture={escape}
    onscrollcapture={(event) => (scrolled = (event.target as Element).scrollTop)}
  ></div>
</div>

<style>
  .editor { position: relative; display: flex; flex-direction: column; height: 100%; container-type: inline-size; }
  .host { position: relative; flex: 1; min-height: 0; }
</style>
