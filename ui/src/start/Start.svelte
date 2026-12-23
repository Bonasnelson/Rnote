<script lang="ts">
  import { onMount } from "svelte";
  import type { PendingRecovery } from "../../../contract/types/PendingRecovery";
  import { chord } from "../keys";
  import { icons } from "../theme/icons";
  import { nameOf, type Recent } from "./shell";

  let { folders, pending, onchoose, onopen, onforget }: {
    folders: Recent[];
    pending: PendingRecovery[];
    onchoose: () => void;
    onopen: (path: string) => void;
    onforget: (path: string) => void;
  } = $props();

  let first: HTMLButtonElement;
  onMount(() => first.focus());

  const kept = (path: string) => pending.some((p) => p.folderPath.toLowerCase() === path.toLowerCase());

  function onkeydown(event: KeyboardEvent) {
    if (chord(event) !== "Ctrl+Shift+O") return;
    event.preventDefault();
    onchoose();
  }
</script>

<svelte:window {onkeydown} />

<main>
  <h1>Choose a folder of notes.</h1>
  <p class="about">RNotes keeps your notes as ordinary Markdown files in a folder on this computer.</p>
  <button class="action primary" bind:this={first} onclick={onchoose}>Choose folder</button>
  {#if folders.length}
    <h2>Recent folders</h2>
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
</main>

<style>
  main { box-sizing: border-box; width: min(480px, 100%); height: 100vh; margin: 0 auto; padding: var(--xxl) var(--lg); overflow: auto; }
  h1 { margin: 0 0 var(--sm); font-size: 20px; font-weight: 600; }
  h2 { margin-top: var(--xl); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { border-bottom: 1px solid var(--border); }
  .recent { display: flex; flex-direction: column; align-items: flex-start; width: 100%; padding: var(--sm); border-color: transparent; text-align: left; }
  .missing { padding: var(--sm); }
  .missing > span, .missing > small { display: block; }
  p { margin: var(--xs) 0 var(--sm); }
  .about { margin: 0 0 var(--lg); color: var(--muted); }
  small { color: var(--muted); font-size: 12px; overflow-wrap: anywhere; }
</style>
