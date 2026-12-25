<!-- Search over every note's text, in the place of the note cards. -->
<script lang="ts">
  import type { SearchList } from "../../../contract/types/SearchList";
  import type { SearchResults } from "../../../contract/types/SearchResults";
  import type { Engine } from "../engine/engine";
  import { arrive, glide } from "../files/glide";
  import { reason } from "../files/problems";
  import { title } from "../files/tree";
  import { icons } from "../theme/icons";
  import { marked } from "./marked";
  import { nameProblem } from "./saved";

  let { engine, changed, query = $bindable(), onopen, onclose }: {
    engine: Engine;
    /** Grows when notes or the index change, so the results are asked for again. */
    changed: number;
    query: string;
    onopen: (path: string, line: number) => void;
    onclose: () => void;
  } = $props();

  const LIMIT = 50;

  let field = $state<HTMLInputElement>();
  let answer = $state.raw<{ query: string; found: SearchResults }>();
  let failed = $state("");
  let at = $state(0);
  let tries = $state(0);
  /** Only the answer to the last question is shown. */
  let asked = 0;

  let saved = $state.raw<SearchList>();
  /** The name being typed for the search on screen; undefined while not saving. */
  let naming = $state<string>();
  let refused = $state("");
  let writing = false;

  async function readSaved() {
    try {
      saved = await engine.call("searches", {});
    } catch (error) {
      refused = `Can't read the saved searches. ${reason(error)}`;
    }
  }
  $effect(() => void readSaved());

  /** True when written. The list is read again either way. */
  async function write(searches: SearchList["searches"]) {
    if (writing || !saved) return false;
    writing = true;
    refused = "";
    let done = false;
    try {
      await engine.call("save_searches", { searches, baseVersion: saved.version });
      done = true;
    } catch (error) {
      refused = (error as { kind?: string }).kind === "conflict" ? "The saved searches had changed. Try again." : reason(error);
    }
    await readSaved();
    writing = false;
    return done;
  }

  async function keepSearch() {
    if (naming === undefined || !saved) return;
    const wrong = nameProblem(saved.searches, naming);
    if (wrong) return void (refused = wrong);
    if (await write([...saved.searches, { name: naming.trim(), query }])) naming = undefined;
  }

  export function focus() {
    field?.focus();
    field?.select();
  }

  $effect(() => {
    void changed;
    void tries;
    const sent = query;
    const mine = ++asked;
    if (!sent.trim()) {
      answer = undefined;
      failed = "";
      return;
    }
    engine.call("search", { query: sent, limit: LIMIT }).then(
      (found) => {
        if (mine !== asked) return;
        answer = { query: sent, found };
        failed = "";
      },
      (error) => {
        if (mine !== asked) return;
        answer = undefined;
        failed = reason(error);
      },
    );
  });

  const groups = $derived.by(() => {
    let next = 0;
    return (answer?.found.notes ?? []).map((note) => ({
      path: note.path,
      name: title(note.path),
      folder: note.path.slice(0, Math.max(0, note.path.lastIndexOf("/"))),
      hits: note.lines.map((line) => ({ at: next++, line: line.line, ...marked(line) })),
    }));
  });
  const hits = $derived(groups.flatMap((group) => group.hits.map((hit) => ({ path: group.path, line: hit.line }))));
  const chosen = $derived(Math.min(at, hits.length - 1));

  const reveal = (element: HTMLElement, on: boolean) => on && element.scrollIntoView({ block: "nearest" });

  function onkeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    const move = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (move) {
      event.preventDefault();
      if (hits.length) at = (chosen + move + hits.length) % hits.length;
    } else if (event.key === "Enter") {
      event.preventDefault();
      const hit = hits[chosen];
      if (hit) onopen(hit.path, hit.line);
    } else if (event.key === "Escape") {
      // Prevented, so the list it is in stays open.
      event.preventDefault();
      onclose();
    }
  }
</script>

<div class="search glass" data-zone="cards" tabindex="-1">
  <div class="field">
    {@html icons.search}
    <input
      bind:this={field}
      role="combobox"
      aria-label="Search all notes"
      aria-expanded="true"
      aria-controls="search-results"
      aria-activedescendant={hits[chosen] ? `hit-${chosen}` : undefined}
      placeholder="Search all notes"
      spellcheck="false"
      autocomplete="off"
      bind:value={query}
      oninput={() => (at = 0)}
      {onkeydown}
    />
  </div>
  <div class="found">
    {#if refused || saved?.problem}<p class="problem" role="alert">{refused || saved?.problem}</p>{/if}
    {#if query.trim() && saved}
      {#if naming === undefined}
        <button class="action keep" onclick={() => ((naming = query.trim()), (refused = ""))}>Save this search</button>
      {:else}
        <form onsubmit={(event) => (event.preventDefault(), void keepSearch())}>
          <input
            aria-label="Name of the saved search"
            bind:value={naming}
            onkeydown={(event) => event.key === "Escape" && (event.preventDefault(), (naming = undefined), (refused = ""))}
            {@attach (element) => (element.focus(), element.select())}
          />
          <button class="action">Save</button>
          <button class="action" type="button" onclick={() => ((naming = undefined), (refused = ""))}>Cancel</button>
        </form>
      {/if}
    {:else if saved?.searches.length}
      <ul aria-label="Saved searches">
        {#each saved.searches as one (one.name)}
          <li>
            <button class="run" title={one.query} onclick={() => ((query = one.query), (at = 0), focus())}>{one.name}</button>
            <button class="drop" aria-label={`Remove saved search ${one.name}`} title="Remove" onclick={() => void write(saved!.searches.filter((other) => other.name !== one.name))}>{@html icons.dismiss}</button>
          </li>
        {/each}
      </ul>
    {/if}
    {#if failed}
      <p class="problem" role="alert">Search failed. {failed}</p>
      <button class="action" onclick={() => tries++}>Try again</button>
    {:else if !query.trim()}
      <p class="none">Type to search all notes.</p>
    {:else if answer}
      {#if answer.found.incomplete}<p role="status">Still indexing. Results may be incomplete.</p>{/if}
      {#if !answer.found.notes.length}<p class="none" role="status">No notes contain “{answer.query.trim()}”.</p>{/if}
    {/if}
    <div id="search-results" role="listbox" aria-label="Results">
      <!-- A result that is gone leaves at once, so the list never shows what no longer matches. -->
      {#each groups as group, i (group.path)}
        <div role="group" aria-label={group.path} animate:glide in:arrive={{ on: i < 12, turn: i }}>
          <div class="note" aria-hidden="true" title={group.path}>
            <span class="name">{group.name}</span>
            <span class="folder">{group.folder}</span>
          </div>
          {#each group.hits as hit (hit.line)}
            <!-- svelte-ignore a11y_click_events_have_key_events (the field above has the keys) -->
            <div
              id="hit-{hit.at}"
              class="hit"
              role="option"
              tabindex="-1"
              aria-selected={hit.at === chosen}
              onmousedown={(event) => event.preventDefault()}
              onclick={() => {
                at = hit.at;
                onopen(group.path, hit.line);
              }}
              {@attach (element) => void reveal(element, hit.at === chosen)}
            >
              <span class="line">{hit.before}<mark>{hit.match}</mark>{hit.after}</span>
            </div>
          {/each}
        </div>
      {/each}
    </div>
    {#if answer?.found.more}<p>Showing the first {LIMIT}</p>{/if}
  </div>
</div>

<style>
  .search { display: flex; flex: none; flex-direction: column; width: min(280px, 60vw); padding-top: 12px; overflow: hidden; }
  .search:focus-visible { outline-offset: -2px; }
  .field { position: relative; flex: none; margin: 0 12px; }
  .field :global(svg) { position: absolute; top: 10px; left: 14px; width: 16px; height: 16px; fill: var(--muted); pointer-events: none; }
  input { padding-left: 36px; border-radius: var(--radius-pill); }
  .found { flex: 1; min-height: 0; padding: var(--sm); overflow: auto; }
  p { margin: 0 0 var(--sm); color: var(--muted); overflow-wrap: anywhere; }
  .none { padding: var(--md) var(--sm); text-align: center; }
  .keep { margin-bottom: var(--sm); }
  form { display: flex; flex-wrap: wrap; gap: var(--sm); margin-bottom: var(--sm); }
  form input { flex: 1 1 100%; padding-left: 12px; }
  ul { margin: 0 0 var(--sm); padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: var(--xs); }
  .run { flex: 1; min-width: 0; min-height: 32px; overflow: hidden; background: none; text-align: left; white-space: nowrap; text-overflow: ellipsis; }
  .run:hover { background: var(--panel); }
  .drop { display: grid; flex: none; place-items: center; width: 32px; min-height: 32px; background: none; }
  .drop :global(svg) { width: 14px; height: 14px; fill: var(--muted); }
  @media (pointer: coarse) { .keep, form button, form input, .run, .drop { min-height: 44px; } .drop { width: 44px; } }
  p.problem { color: var(--error); }
  .note { display: flex; align-items: baseline; gap: var(--sm); margin-top: var(--sm); padding: 0 var(--sm); }
  .name { flex: none; max-width: 70%; font-weight: 700; }
  .folder { min-width: 0; color: var(--muted); font-size: 12px; }
  .note span { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .hit { min-height: 24px; padding: var(--xs) var(--sm); border-radius: var(--radius-sm); cursor: pointer; }
  .hit:hover { background: var(--panel); }
  .hit[aria-selected="true"] { background: var(--wash); outline: 2px solid var(--accent); outline-offset: -2px; }
  .line { display: -webkit-box; overflow: hidden; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; }
  mark { background: none; color: var(--accent); font-weight: 600; }
</style>
