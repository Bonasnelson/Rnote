<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  // A native modal dialog: Esc closes it and focus goes back where it was.
  let { heading, onclose, children }: {
    heading: string;
    onclose: () => void;
    children: Snippet<[close: () => void]>;
  } = $props();

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog bind:this={dialog} aria-label={heading} {onclose}>
  <h2>{heading}</h2>
  {@render children(() => dialog.close())}
</dialog>

<style>
  dialog {
    width: min(400px, 100% - 32px);
    padding: var(--lg);
    border: 1px solid var(--border);
    border-radius: var(--radius-md);
    background: var(--surface);
    color: var(--text);
    overflow-wrap: anywhere;
    box-shadow: var(--shadow);
    animation: enter 200ms ease-out;
  }
  dialog::backdrop { background: transparent; }
  @keyframes enter { from { opacity: 0; transform: translateY(4px); } }
</style>
