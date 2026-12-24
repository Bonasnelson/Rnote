<script lang="ts">
  import { onMount } from "svelte";
  import { flip } from "svelte/animate";
  import { expoOut } from "svelte/easing";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { base, time } from "../theme/motion";
  import { rank } from "./rank";

  let { engine, onopen, onclose, heading = "Go to note" }: { engine: Engine; onopen: (path: string) => void; onclose: () => void; heading?: string } = $props();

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

<Floating {heading} wide {onclose}>
  {#snippet children(close)}
    <div class="field">
      {@html icons.search}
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
    </div>
    <ul id="switcher-notes" role="listbox" aria-label="Notes" class={{ some: offered.length }} style:--at={at}>
      {#each offered as note, i (note.path)}
        <!-- svelte-ignore a11y_click_events_have_key_events (the field above has the keys) -->
        <li animate:flip={{ duration: time(base), easing: expoOut }} id="switcher-{i}" role="option" aria-selected={i === at} onclick={() => choose(note.path, close)} {@attach (element) => void reveal(element, i === at)}>
          <span class="name">{note.name}</span>
          <span class="folder">{note.folder}</span>
        </li>
      {/each}
    </ul>
    {#if failed}
      <p class="problem" role="alert">{@html icons.warning}<span>Can't list notes. {failed}</span></p>
    {:else if !paths}
      <p class="empty wait" role="status">Reading notes…</p>
    {:else if !offered.length}
      <p class="empty" role="status">{query.trim() ? `No notes match “${query.trim()}”.` : "No notes yet."}</p>
    {/if}
  {/snippet}
</Floating>

<style>
  .field { position: relative; }
  .field :global(svg) { position: absolute; top: 14px; left: 14px; width: 16px; height: 16px; fill: var(--muted); }
  ul { position: relative; isolation: isolate; max-height: min(320px, 50vh); margin: var(--sm) 0 0; padding: 0; overflow: auto; list-style: none; }
  li { display: flex; justify-content: space-between; align-items: center; gap: var(--md); height: 36px; padding: 0 12px; border-radius: var(--radius-sm); cursor: pointer; }
  input { height: 44px; padding-left: 40px; border-radius: var(--radius-pill); font-size: 16px; }
  li:hover { background: var(--panel); }
  li[aria-selected="true"] { background: transparent; }
  /* The current row's ground slides from row to row. */
  .some::before { content: ""; position: absolute; z-index: -1; inset: 0 0 auto; height: 36px; border-radius: var(--radius-sm); background: var(--wash); outline: 2px solid var(--accent); outline-offset: -2px; transform: translateY(calc(var(--at) * 36px)); transition: transform var(--fast) var(--out); }
  span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .name { flex: none; max-width: 70%; }
  .folder { color: var(--muted); }
  .empty, .problem { margin: var(--sm) 0 0; }
  .empty { color: var(--muted); }
  /* Said only when it takes long enough to notice. */
  .wait { animation: show var(--base) ease-out 400ms backwards; }
  @keyframes show { from { opacity: 0; } }
</style>
