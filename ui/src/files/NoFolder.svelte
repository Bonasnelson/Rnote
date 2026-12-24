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

<h2>No folder open</h2>
{#if problem}
  <p class="problem" role="alert">{@html icons.warning}{problem}</p>
{/if}
<button class="action" onclick={onchoose}>Open folder</button>
{#if folders.length}
  <h3>Recent folders</h3>
  <ul>
    {#each folders as folder (folder.path)}
      <li>
        {#if folder.available}
          <button class="recent" onclick={() => onopen(folder.path)}>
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
  h2 { margin: 0 0 var(--sm); padding: 0 var(--xs); }
  h3 { margin: var(--lg) 0 var(--sm); padding: 0 var(--xs); font-size: 13px; font-weight: 400; color: var(--muted); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { margin-bottom: var(--sm); }
  .recent { display: flex; flex-direction: column; align-items: flex-start; width: 100%; padding: var(--xs); text-align: left; overflow-wrap: anywhere; }
  .missing { padding: var(--xs); overflow-wrap: anywhere; }
  .missing > span, .missing > small { display: block; }
  p { margin: var(--xs) 0 var(--sm); }
  small { color: var(--muted); font-size: 12px; overflow-wrap: anywhere; }
</style>
