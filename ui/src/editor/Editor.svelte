<script lang="ts">
  import { isolateHistory, redo, undo } from "@codemirror/commands";
  import { EditorView } from "@codemirror/view";
  import { onMount, untrack } from "svelte";
  import { applyFormat, type Format } from "./format";
  import { noteShelf } from "./state";
  import { zoomed } from "./zoom";

  // No path while there is nothing to show: the view keeps the last note until there is.
  let { path, text = "", caret = 0, readOnly = false, zoom = 1, onzoom, onedit }: {
    path?: string;
    text?: string;
    caret?: number;
    readOnly?: boolean;
    zoom?: number;
    onzoom: (zoom: number) => void;
    onedit: (path: string, text: { toString(): string }) => void;
  } = $props();

  const shelf = noteShelf(
    EditorView.updateListener.of((update) => {
      if (update.docChanged && shelf.current !== undefined) onedit(shelf.current, update.state.doc);
    }),
  );
  let host: HTMLElement;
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
      view!.setState(next.state);
      if (next.scroll) view!.dispatch({ effects: next.scroll });
    });
  });

  $effect(() => {
    void zoom;
    view?.requestMeasure();
  });

  export const focus = () => view?.focus();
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
    view.setState(state);
    view.dispatch({ effects: scroll });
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

<div class="editor" style:--zoom={zoom} bind:this={host}></div>

<style>
  .editor { height: 100%; }
</style>
