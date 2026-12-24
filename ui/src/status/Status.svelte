<script lang="ts">
  import type { SaveState } from "../save/saver";
  import { icons } from "../theme/icons";
  import { countShown } from "./count";

  // `state` is of the note on screen ("new": it has no file yet); `failed` counts every note that could not be written.
  let { state, failed }: { state?: SaveState | "new"; failed: number } = $props();

  const words = { saved: "Saved", saving: "Saving…", failed: "Not saved", new: "Not saved yet" };
  const count = $derived(countShown(state, failed));
</script>

{#if state}
  <span class={["save", { bad: state === "failed" }]}>
    {#if state === "failed"}{@html icons.warning}{/if}{words[state]}{#if state === "saved"}<span class="tick">{@html icons.checkmark}</span>{/if}
  </span>
{/if}
{#if count}
  <span>{count} {count === 1 ? "note" : "notes"} not saved</span>
{/if}
<!-- Only a failure is announced; "Saved" would be said over and over. -->
<span class="said" role="alert">{failed ? "Not saved" : ""}</span>

<style>
  .save { display: flex; align-items: center; gap: var(--xs); }
  .bad { color: var(--error); }
  /* It draws itself from its left end, once for each time a note is saved. */
  .tick { display: flex; animation: draw var(--slow) var(--out); }
  @keyframes draw { from { clip-path: inset(0 100% 0 0); } to { clip-path: inset(0); } }
  .save :global(svg) { width: 16px; height: 16px; fill: currentColor; }
</style>
