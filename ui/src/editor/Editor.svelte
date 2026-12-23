<script lang="ts">
  import { EditorView } from "@codemirror/view";
  import { onMount, untrack } from "svelte";
  import { noteShelf } from "./state";
  import { zoomed } from "./zoom";

  let { path, text }: { path: string; text: string } = $props();

  const shelf = noteShelf();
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
    // A new `text` for the same note is not a switch; reloading arrives with outside changes.
    if (view) view.setState(untrack(() => shelf.show(at, text, view!.state)));
  });

  $effect(() => {
    void zoom;
    view?.requestMeasure();
  });

  export const focus = () => view?.focus();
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
