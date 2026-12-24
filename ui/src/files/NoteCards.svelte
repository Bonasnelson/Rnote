<!-- One card for each note of the folder shown, newest first. Only the visible ones are drawn. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Engine } from "../engine/engine";
  import type { TagColor } from "../start/shell";
  import Menu from "../menu/Menu.svelte";
  import Chip from "../tags/Chip.svelte";
  import { colorOf } from "../tags/tally";
  import { CARD, cards, move, wanted, when, type Texts } from "./cards";
  import type { Library } from "./library";
  import { shown, title } from "./tree";

  let { engine, library, folder, only, tags, colors, current, selected = $bindable(), onopen, onrename, ondelete }: {
    engine: Engine;
    library: Library;
    folder: string;
    /** The notes of the chosen tag; then they show instead of a folder's. */
    only?: ReadonlySet<string>;
    /** Each note's tags, by its path. */
    tags: ReadonlyMap<string, string[]>;
    colors: Record<string, TagColor>;
    current?: string;
    selected: string;
    onopen: (path: string) => void;
    onrename: (path: string) => void;
    ondelete: (path: string) => void;
  } = $props();

  /** The note whose context menu is open. */
  let menu = $state<string>();

  let scroller = $state<HTMLElement>();
  let top = $state(0);
  let height = $state(0);
  let texts = $state.raw<Texts>(new Map());

  const all = $derived(cards(library.entries, folder, only));
  const at = $derived(all.findIndex((card) => card.path === selected));
  const range = $derived(shown(all.length, top, height, CARD));
  const visible = $derived(all.slice(range.start, range.end));

  async function read(paths: string[], asked: typeof visible) {
    const got = await engine.call("excerpts", { paths });
    const next = new Map(texts);
    paths.forEach((path, i) => {
      next.set(path, { modified: asked.find((card) => card.path === path)!.modified, text: got[i] ?? "" });
    });
    texts = next;
  }

  $effect(() => {
    const asked = visible;
    const paths = wanted(asked, untrack(() => texts));
    // A folder that cannot be reached says so on the page.
    if (paths.length) void read(paths, asked).catch((error) => console.warn(error));
  });

  // Another folder or tag starts at its top; new counts of the same one do not.
  const shows = $derived(only ? [...only].join("\n") : folder);
  $effect(() => {
    void shows;
    if (scroller) scroller.scrollTop = 0;
  });

  function open(index: number) {
    const card = all[index];
    if (!card) return;
    selected = card.path;
    onopen(card.path);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.shiftKey) return;
    if (event.key === "Delete" && at >= 0) {
      event.preventDefault();
      return ondelete(all[at]!.path);
    }
    const index = move(all.length, at, event.key);
    if (index === null) return;
    event.preventDefault();
    if (event.key === "Enter") return open(index);
    selected = all[index]!.path;
    if (!scroller) return;
    if (index * CARD < scroller.scrollTop) scroller.scrollTop = index * CARD;
    else if ((index + 1) * CARD > scroller.scrollTop + height) scroller.scrollTop = (index + 1) * CARD - height;
  }
</script>

<div class="cards" data-zone="cards" tabindex="-1">
  {#if library.status !== "reading" && !all.length}
    <p>No notes yet.</p>
  {:else}
    <div
      class="list"
      role="listbox"
      aria-label="Notes"
      tabindex="0"
      aria-activedescendant={at >= range.start && at < range.end ? `card-${at}` : undefined}
      bind:this={scroller}
      bind:clientHeight={height}
      onscroll={(event) => (top = event.currentTarget.scrollTop)}
      onfocus={() => at < 0 && (selected = current ?? all[0]?.path ?? "")}
      {onkeydown}
      oncontextmenu={(event) => {
        // The keyboard's menu key comes here for the selected note.
        event.preventDefault();
        if (at >= 0) menu = all[at]!.path;
      }}
    >
      <div class="all" style:height="{all.length * CARD}px">
        {#each visible as card, i (card.path)}
          {const index = $derived(range.start + i)}
          {const mine = $derived(tags.get(card.path) ?? [])}
          <!-- svelte-ignore a11y_click_events_have_key_events (the list takes the keys) -->
          <div
            id="card-{index}"
            class={["card", { selected: index === at, current: card.path === current, tagged: mine.length > 0 }]}
            role="option"
            tabindex="-1"
            aria-posinset={index + 1}
            aria-setsize={all.length}
            aria-selected={index === at}
            aria-current={card.path === current ? "page" : undefined}
            title={card.name}
            style:top="{index * CARD}px"
            onmousedown={(event) => event.preventDefault()}
            oncontextmenu={() => (selected = card.path)}
            onclick={() => {
              scroller?.focus();
              open(index);
            }}
          >
            <div class="head">
              <span class="name">{card.name}</span>
              <span class="date">{when(card.modified)}</span>
            </div>
            <div class="text">{texts.get(card.path)?.text}</div>
            {#if mine.length}
              <div class="chips">
                {#each mine.slice(0, 2) as name (name)}<Chip {name} color={colorOf(colors, name)} />{/each}
                {#if mine.length > 2}<span class="more">+{mine.length - 2}</span>{/if}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

{#if menu !== undefined}
  {const path = $derived(menu)}
  <Menu
    heading={title(path)}
    commands={[
      { label: "Rename", keys: "F2", run: () => onrename(path) },
      { label: "Delete", keys: "Delete", run: () => ondelete(path) },
    ]}
    onclose={() => (menu = undefined)}
  />
{/if}

<style>
  .cards { display: flex; flex: none; flex-direction: column; width: min(300px, 60vw); border-right: 1px solid var(--border); background: var(--panel); }
  .cards:focus-visible { outline-offset: -2px; }
  p { margin: 0; padding: var(--md); color: var(--muted); }
  .list { flex: 1; min-height: 0; margin: var(--sm) 0 0; padding: 0 var(--sm); overflow: auto; }
  .list:focus-visible { outline-offset: -2px; }
  .all { position: relative; }
  .card {
    position: absolute;
    left: 0;
    right: 0;
    height: 88px;
    padding: var(--sm);
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    background: var(--surface);
  }
  .card.current { background: var(--wash); }
  .list:focus-visible .card.selected { outline: 2px solid var(--accent); outline-offset: -2px; }
  .head { display: flex; align-items: baseline; gap: var(--sm); }
  .name { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-weight: 600; }
  .current .name { color: var(--accent); }
  .date { flex: none; color: var(--muted); font-size: 12px; }
  .text {
    display: -webkit-box;
    margin-top: var(--xs);
    overflow: hidden;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
  /* The card keeps its height: one line of text makes room for the chips. */
  .tagged .text { -webkit-line-clamp: 1; line-clamp: 1; }
  .chips { display: flex; align-items: center; gap: var(--xs); margin-top: var(--xs); overflow: hidden; }
  .chips :global(.chip) { min-width: 0; height: 18px; }
  .more { flex: none; color: var(--muted); font-size: 12px; }
</style>
