<!-- The left panel: the app's name, the file list or the no-folder panel, and Create. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { icons } from "../theme/icons";

  let { focus = false, oncreate, children }: {
    /** There is no list to take the focus, so Create does. */
    focus?: boolean;
    oncreate: () => void;
    children: Snippet;
  } = $props();

  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body) element.focus();
    });
</script>

<div class="sidebar">
  <div class="name">{@html icons.app}RNotes</div>
  <div class="panel">{@render children()}</div>
  <button class="action primary" title="New note (Ctrl+N)" {@attach focus ? claim : undefined} onclick={oncreate}>
    {@html icons.compose}Create
  </button>
</div>

<style>
  .sidebar {
    display: flex;
    flex: none;
    flex-direction: column;
    gap: var(--md);
    width: min(220px, 40vw);
    padding: var(--sm);
    border-right: 1px solid var(--border);
    background: var(--surface);
  }
  .name { display: flex; align-items: center; gap: var(--sm); padding: var(--xs); font-size: 15px; font-weight: 600; }
  .name :global(svg) { width: 20px; height: 20px; fill: var(--accent); }
  .panel { display: flex; flex: 1; flex-direction: column; min-height: 0; overflow: auto; }
  button { display: flex; flex: none; align-items: center; justify-content: center; gap: var(--sm); }
  button :global(svg) { width: 16px; height: 16px; fill: currentColor; }
</style>
