<script lang="ts">
  import { onMount, type Snippet } from "svelte";

  // A native modal dialog: Esc closes it and focus goes back where it was.
  let { heading, anchor, wide = false, onclose, children }: {
    heading: string;
    /** The button to open at: above it, or below one in the top half. Without one the dialog is centred. */
    anchor?: HTMLElement;
    /** The switcher's width; it hangs from the top, so it does not jump as its list changes. */
    wide?: boolean;
    onclose: () => void;
    children: Snippet<[close: () => void]>;
  } = $props();

  const at = $derived(anchor?.getBoundingClientRect());
  const below = $derived(at !== undefined && at.top < innerHeight / 2);

  let dialog: HTMLDialogElement;
  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  class={{ anchored: at, wide }}
  style:--left={at && `${at.left}px`}
  style:--top={at && (below ? `${at.bottom + 4}px` : "auto")}
  style:--bottom={at && (below ? "auto" : `${innerHeight - at.top + 4}px`)}
  style:--room={at && `${(below ? innerHeight - at.bottom : at.top) - 12}px`}
  aria-label={heading}
  {onclose}
>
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
  .wide { width: min(480px, 100% - 32px); margin-top: var(--xxl); }
  .anchored {
    margin: 0;
    /* 416px is the widest dialog and the 16px left beside it. */
    inset: var(--top) auto var(--bottom) max(16px, min(var(--left), 100vw - 416px));
    max-height: var(--room);
  }
  dialog::backdrop { background: var(--scrim); }
  /* A menu opens at its button and dims nothing. */
  .anchored::backdrop { background: transparent; }
  h2 { font-size: 15px; }
  @keyframes enter { from { opacity: 0; transform: translateY(4px); } }
</style>
