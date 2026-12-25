<!-- The left panel: search, the file list or the no-folder panel, Today and New note. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { icons } from "../theme/icons";

  let { focus = false, oncreate, onsearch, ontoday, children }: {
    /** There is no list to take the focus, so New note does. */
    focus?: boolean;
    oncreate: () => void;
    /** Left out while there is no folder to search. */
    onsearch?: () => void;
    /** Left out while there is no folder for the daily note. */
    ontoday?: () => void;
    children: Snippet;
  } = $props();

  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body) element.focus();
    });
</script>

<div class="sidebar glass">
  {#if onsearch}
    <button class="search" title="Search all notes (Ctrl+Shift+F)" onclick={onsearch}>{@html icons.search}Search all notes</button>
  {/if}
  <div class="panel">{@render children()}</div>
  {#if ontoday}
    <button class="action today" title="Open today's note (Ctrl+Shift+D)" onclick={ontoday}>Today</button>
  {/if}
  <button class="action primary" title="New note (Ctrl+N)" {@attach focus ? claim : undefined} onclick={oncreate}>
    {@html icons.compose}New note
  </button>
</div>

<style>
  .sidebar { display: flex; flex: none; flex-direction: column; gap: var(--md); width: min(220px, 40vw); padding: 12px; }
  .panel { display: flex; flex: 1; flex-direction: column; min-height: 0; overflow: auto; }
  button { display: flex; flex: none; align-items: center; justify-content: center; gap: var(--sm); }
  .search { justify-content: flex-start; overflow: hidden; white-space: nowrap; height: 36px; border-radius: var(--radius-pill); color: var(--muted); }
  .search:hover { color: var(--text); }
  button :global(svg) { flex: none; width: 16px; height: 16px; fill: currentColor; }
  .today { height: 36px; }
  @media (pointer: coarse) { .today { height: 44px; } }
  .primary { height: 40px; }
</style>
