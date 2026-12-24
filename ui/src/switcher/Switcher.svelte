<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { rank } from "./rank";

  let { engine, onopen, onclose }: { engine: Engine; onopen: (path: string) => void; onclose: () => void } = $props();

  /** More than this is not looked through by eye: typing narrows it. */
  const SHOWN = 50;

  let paths = $state.raw<string[]>();
  let failed = $state("");
  let query = $state("");
  let at = $state(0);
  const offered = $derived(paths ? rank(paths, query).slice(0, SHOWN) : []);

  onMount(() => {
    engine.call("note_names", {}).then(
      (notes) => (paths = notes.map((note) => note.path)),
      (error) => (failed = reason(error)),
    );
  });

  // Native dialogs focus their first control, which is this field.
  const reveal = (element: HTMLElement, chosen: boolean) => chosen && element.scrollIntoView({ block: "nearest" });

  function choose(path: string, close: () => void) {
    close();
    onopen(path);
  }

  function onkeydown(event: KeyboardEvent, close: () => void) {
    if (event.isComposing) return;
    const move = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (move) {
      event.preventDefault();
      if (offered.length) at = (at + move + offered.length) % offered.length;
    } else if (event.key === "Enter") {
      event.preventDefault();
      const note = offered[at];
      if (note) choose(note.path, close);
    }
  }
</script>

<Floating heading="Go to note" wide {onclose}>
  {#snippet children(close)}
    <input
      role="combobox"
      aria-label="Note name"
      aria-expanded="true"
      aria-controls="switcher-notes"
      aria-activedescendant={offered[at] ? `switcher-${at}` : undefined}
      placeholder="Note name"
      spellcheck="false"
      autocomplete="off"
      bind:value={query}
      oninput={() => (at = 0)}
      onkeydown={(event) => onkeydown(event, close)}
    />
    <ul id="switcher-notes" role="listbox" aria-label="Notes">
      {#each offered as note, i (note.path)}
        <!-- svelte-ignore a11y_click_events_have_key_events (the field above has the keys) -->
        <li id="switcher-{i}" role="option" aria-selected={i === at} onclick={() => choose(note.path, close)} {@attach (element) => void reveal(element, i === at)}>
          <span class="name">{note.name}</span>
          <span class="folder">{note.folder}</span>
        </li>
      {/each}
    </ul>
    {#if failed}
      <p class="problem" role="alert">Can't list notes. {failed}</p>
    {:else if paths && !offered.length}
      <p class="empty" role="status">{query.trim() ? `No notes match “${query.trim()}”.` : "No notes yet."}</p>
    {/if}
  {/snippet}
</Floating>

<style>
  ul { max-height: min(320px, 50vh); margin: var(--sm) 0 0; padding: 0; overflow: auto; list-style: none; }
  li { display: flex; justify-content: space-between; align-items: center; gap: var(--md); min-height: 28px; padding: 0 var(--sm); border-radius: var(--radius-sm); cursor: pointer; }
  li:hover { background: var(--panel); }
  li[aria-selected="true"] { background: var(--wash); outline: 2px solid var(--accent); outline-offset: -2px; }
  span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .name { flex: none; max-width: 70%; }
  .folder { color: var(--muted); }
  .empty, .problem { margin: var(--sm) 0 0; }
  .empty { color: var(--muted); }
</style>
