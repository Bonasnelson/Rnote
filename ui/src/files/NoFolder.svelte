<!-- The file list's place when no folder is open, or the open one cannot be read. -->
<script lang="ts">
  import type { PendingRecovery } from "../../../contract/types/PendingRecovery";
  import { nameOf, type Recent } from "../start/shell";
  import { icons } from "../theme/icons";

  let { problem, folders, pending, onchoose, onopen, onforget }: {
    problem?: string;
    folders: Recent[];
    pending: PendingRecovery[];
    onchoose: () => void;
    onopen: (path: string) => void;
    onforget: (path: string) => void;
  } = $props();

  const kept = (path: string) => pending.some((p) => p.folderPath.toLowerCase() === path.toLowerCase());
</script>

<div class={["first", { alone: !folders.length }]}>
  <span class="picture" aria-hidden="true">{@html icons.folder}</span>
  <h2>No folder open</h2>
  {#if problem}
    <p class="problem" role="alert">{@html icons.warning}{problem}</p>
  {:else}
    <p>Open a folder of Markdown notes, or an empty one to start in.</p>
  {/if}
  <button class="action" onclick={onchoose}>Open folder</button>
</div>
{#if folders.length}
  <h3>Recent folders</h3>
  <ul>
    {#each folders as folder (folder.path)}
      <li>
        {#if folder.available}
          <button class="recent" onclick={() => onopen(folder.path)}>
            {@html icons.folder}
            <span>{nameOf(folder.path)}</span>
            <small>{folder.path}</small>
          </button>
        {:else}
          <div class="missing">
            <span>{nameOf(folder.path)}</span>
            <small>{folder.path}</small>
            <p class="problem">{@html icons.warning}This folder can't be found.</p>
            {#if kept(folder.path)}
              <p>Unsaved text from {nameOf(folder.path)} is kept. It comes back when the folder opens.</p>
            {/if}
            <button onclick={() => onforget(folder.path)}>Remove from list</button>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .first { display: flex; flex-direction: column; align-items: center; padding: var(--md) var(--sm); text-align: center; }
  .alone { margin-block: auto; }
  .picture { display: grid; place-items: center; width: var(--xxl); height: var(--xxl); margin-bottom: 12px; border-radius: var(--radius-md); background: var(--wash); color: var(--accent); }
  .picture :global(svg) { width: 24px; height: 24px; fill: currentColor; }
  h2 { margin: 0; }
  p { margin: var(--xs) 0 0; color: var(--muted); }
  .problem { color: var(--error); text-align: left; }
  .action { align-self: stretch; margin-top: var(--md); }
  h3 { margin: var(--sm) 0; padding: 0 var(--sm); font-size: 12px; font-weight: 650; color: var(--muted); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { margin-bottom: var(--xs); }
  .recent { display: grid; grid-template-columns: 16px 1fr; align-items: center; gap: 0 var(--sm); width: 100%; padding: var(--sm); background: transparent; text-align: left; overflow-wrap: anywhere; }
  .recent:hover { background: var(--panel); }
  .recent :global(svg) { width: 16px; height: 16px; fill: var(--muted); }
  .recent small { grid-column: 2; }
  .missing { padding: var(--sm); overflow-wrap: anywhere; }
  .missing > span, .missing > small { display: block; }
  .missing button { margin-top: var(--sm); }
  small { color: var(--muted); font-size: 12px; }
</style>
