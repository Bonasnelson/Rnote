<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { fast, time } from "./motion";

  // A native modal dialog: Esc closes it and focus goes back where it was.
  let { heading, anchor, wide = false, large = false, onclose, children }: {
    heading: string;
    /** The button to open at: above it, or below one in the top half. Without one the dialog is centred. */
    anchor?: HTMLElement;
    /** The switcher's width; it hangs from the top, so it does not jump as its list changes. */
    wide?: boolean;
    /** Nearly the whole window, for something that needs the room. */
    large?: boolean;
    onclose: () => void;
    children: Snippet<[close: () => void]>;
  } = $props();

  const at = $derived(anchor?.getBoundingClientRect());
  const below = $derived(at !== undefined && at.top < innerHeight / 2);

  let dialog: HTMLDialogElement;
  function show() {
    if (dialog.open) return;
    dialog.showModal();
    // It grows out of the button that opened it.
    if (at) dialog.style.transformOrigin = `${at.left + at.width / 2 - dialog.offsetLeft}px ${below ? 0 : dialog.offsetHeight}px`;
  }
  onMount(show);
  /** Keeps the closed dialog for as long as the styles below let it fade. */
  const stay = (_: Element) => ({ duration: time(fast) });
</script>

<dialog
  bind:this={dialog}
  class={{ anchored: at, wide, large }}
  style:--left={at && `${at.left}px`}
  style:--top={at && (below ? `${at.bottom + 4}px` : "auto")}
  style:--bottom={at && (below ? "auto" : `${innerHeight - at.top + 4}px`)}
  style:--room={at && `${(below ? innerHeight - at.bottom : at.top) - 12}px`}
  aria-label={heading}
  transition:stay
  onintrostart={show /* opened again while it fades, it is the same element */}
  {onclose}
>
  <h2>{heading}</h2>
  {@render children(() => dialog.close())}
</dialog>

<style>
  dialog {
    width: min(400px, 100% - 32px);
    padding: var(--lg);
    border: 0;
    border-radius: var(--radius-lg);
    background: var(--surface);
    color: var(--text);
    overflow-wrap: anywhere;
    box-shadow: inset 0 0 0 1px var(--rim), var(--shadow);
    animation: grow var(--slow) var(--out);
  }
  dialog, dialog::backdrop { transition: opacity var(--fast) ease-out, display var(--fast) allow-discrete, overlay var(--fast) allow-discrete; }
  /* Closed, it only fades: focus and clicks already belong to the page. */
  dialog:not([open]), dialog:not([open])::backdrop { opacity: 0; pointer-events: none; }
  .wide { width: min(560px, 100% - 32px); margin-top: var(--xxl); }
  .large { width: calc(100% - 64px); max-width: none; height: calc(100% - 96px); max-height: none; }
  .large[open] { display: flex; flex-direction: column; }
  .anchored {
    margin: 0;
    padding: var(--md);
    /* 416px is the widest dialog and the 16px left beside it. */
    inset: var(--top) auto var(--bottom) max(16px, min(var(--left), 100vw - 416px));
    max-height: var(--room);
  }
  dialog::backdrop { background: var(--scrim); animation: dim var(--base) ease-out; }
  h2 { font-size: 18px; }
  .anchored h2 { padding: 0 var(--sm); font-size: 15px; }
  @keyframes grow { from { opacity: 0; transform: scale(0.88); } }
  @keyframes dim { from { opacity: 0; } }
</style>
