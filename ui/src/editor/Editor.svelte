<script lang="ts">
  import { EditorView } from "@codemirror/view";
  import { onMount, untrack } from "svelte";
  import { noteShelf } from "./state";
  import { zoomed } from "./zoom";

  // No path while there is nothing to show: the view keeps the last note until there is.
  let { path, text = "", caret = 0, onedit }: {
    path?: string;
    text?: string;
    caret?: number;
    onedit: (path: string, text: { toString(): string }) => void;
  } = $props();

  const shelf = noteShelf(
    EditorView.updateListener.of((update) => {
      if (update.docChanged && shelf.current !== undefined) onedit(shelf.current, update.state.doc);
    }),
  );
  let host: HTMLElement;
  let view = $state.raw<EditorView>();
  // Kept for the session only; the settings file remembers it from the shell task on.
  let zoom = $state(1);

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
      const next = shelf.show(at, text, leaving, caret);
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
  export const zoomBy = (how: "in" | "out" | "reset") => void (zoom = zoomed(zoom, how));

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
