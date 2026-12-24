<!-- One card for each note of the folder shown, newest first, under the day it was written. Only the visible ones are drawn. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Engine } from "../engine/engine";
  import type { TagColor } from "../start/shell";
  import Menu from "../menu/Menu.svelte";
  import Chip from "../tags/Chip.svelte";
  import { colorOf } from "../tags/tally";
  import { icons } from "../theme/icons";
  import { CARD, cards, grouped, HEADING, move, topOf, wanted, when, type Texts } from "./cards";
  import { arrive, glide, leave } from "./glide";
  import type { Library } from "./library";
  import { idsFor, shown, title } from "./tree";

  let { engine, library, folder, only, tags, colors, current, selected = $bindable(), onopen, onrename, ondelete, onhistory }: {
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
    onhistory: (path: string) => void;
  } = $props();

  /** The note whose context menu is open. */
  let menu = $state<string>();

  let scroller = $state<HTMLElement>();
  let top = $state(0);
  let height = $state(0);
  let texts = $state.raw<Texts>(new Map());

  const all = $derived(cards(library.entries, folder, only));
  const at = $derived(all.findIndex((card) => card.path === selected));
  /** Today; notes change group at midnight, also after a sleep. */
  let day = $state(new Date().toDateString());
  $effect(() => {
    const tick = setInterval(() => (day = new Date().toDateString()), 60_000);
    return () => clearInterval(tick);
  });
  const groups = $derived.by(() => {
    void day;
    return grouped(all);
  });
  // The spare cards `shown` adds are more than all headings are high.
  const range = $derived(shown(all.length, top, height, CARD));
  const visible = $derived(all.slice(range.start, range.end));
  /** The block of colour under the open note's card: at most one, which moves from card to card. */
  const here = $derived.by(() => {
    const index = all.findIndex((card) => card.path === current);
    return index < 0 ? [] : [{ index, top: topOf(groups, index) }];
  });

  const idOf = idsFor("card");
  /** The ids of the drawn cards of a group. */
  const owned = ({ from, to }: (typeof groups)[number]) =>
    all.slice(Math.max(from, range.start), Math.max(from, Math.min(to, range.end))).map((card) => idOf(card.path)).join(" ");

  /** Cards move when the list changes. Those met by scrolling are simply there, and nothing moves beside a person who types. */
  const wave = { on: true, other: false };
  $effect.pre(() => {
    void all;
    wave.on = !document.activeElement?.closest(".cm-content");
    wave.other = false;
  });
  // The block of colour always slides to another note.
  $effect.pre(() => {
    void current;
    wave.other = true;
  });
  const turn = (index: number) => index - Math.floor(untrack(() => top) / CARD);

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
  $effect.pre(() => {
    void shows;
    top = 0;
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
    const card = topOf(groups, index);
    // The first card of a group brings its heading into view.
    const from = groups.some((group) => group.from === index) ? card - HEADING : card;
    if (from < scroller.scrollTop) scroller.scrollTop = from;
    else if (card + CARD > scroller.scrollTop + height) scroller.scrollTop = card + CARD - height;
  }
</script>

<div class="cards glass" data-zone="cards" tabindex="-1">
  {#if library.status !== "reading" && !all.length}
    <div class="none">
      {@html icons.compose}
      <h2>No notes yet</h2>
      <p>Press New note to write the first one. It shows here once it is saved in this folder.</p>
    </div>
  {:else}
    <div
      class="list"
      role="listbox"
      aria-label="Notes"
      tabindex="0"
      aria-activedescendant={at >= range.start && at < range.end ? idOf(selected) : undefined}
      bind:this={scroller}
      bind:clientHeight={height}
      onscroll={(event) => {
        wave.on = false;
        top = event.currentTarget.scrollTop;
      }}
      onfocus={() => at < 0 && (selected = current ?? all[0]?.path ?? "")}
      {onkeydown}
      oncontextmenu={(event) => {
        // The keyboard's menu key comes here for the selected note.
        event.preventDefault();
        if (at >= 0) menu = all[at]!.path;
      }}
    >
      <div class="all" style:height="{all.length * CARD + groups.length * HEADING}px">
        {#each groups as group, i (group.name)}
          <!-- The cards lie beside the headings so they can move between groups; aria-owns puts them inside. -->
          <div
            class="heading"
            role="group"
            aria-label={group.name}
            aria-owns={owned(group) || undefined}
            style:top="{group.from * CARD + i * HEADING}px"
            animate:glide={{ on: wave.on }}
            in:arrive|global={{ on: wave.on, turn: turn(group.from) }}
            out:leave={{ on: wave.on }}
          >
            <span aria-hidden="true">{group.name}</span>
          </div>
        {/each}
        {#each here as spot ("here")}
          <div class="here" style:top="{spot.top}px" animate:glide={{ on: wave.on || wave.other }} in:arrive|global={{ on: wave.on, turn: turn(spot.index) }} out:leave></div>
        {/each}
        {#each visible as card, i (card.path)}
          {const index = $derived(range.start + i)}
          {const mine = $derived(tags.get(card.path) ?? [])}
          <!-- svelte-ignore a11y_click_events_have_key_events (the list takes the keys) -->
          <div
            id={idOf(card.path)}
            class={["card", { selected: index === at, current: card.path === current, tagged: mine.length > 0 }]}
            role="option"
            tabindex="-1"
            aria-posinset={index + 1}
            aria-setsize={all.length}
            aria-selected={index === at}
            aria-current={card.path === current ? "page" : undefined}
            title={card.name}
            style:top="{topOf(groups, index)}px"
            animate:glide={{ on: wave.on }}
            in:arrive|global={{ on: wave.on, turn: turn(index) }}
            out:leave={{ on: wave.on }}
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
      { label: "History", run: () => onhistory(path) },
      { label: "Rename", keys: "F2", run: () => onrename(path) },
      { label: "Delete", keys: "Delete", run: () => ondelete(path) },
    ]}
    onclose={() => (menu = undefined)}
  />
{/if}

<style>
  .cards { display: flex; flex: none; flex-direction: column; width: min(280px, 60vw); overflow: hidden; }
  .cards:focus-visible { outline-offset: -2px; }
  .none { display: flex; flex: 1; flex-direction: column; align-items: center; justify-content: center; padding: var(--lg); color: var(--muted); text-align: center; }
  .none :global(svg) { width: var(--xl); height: var(--xl); margin-bottom: 12px; fill: currentColor; }
  .none h2 { margin-bottom: var(--xs); color: var(--text); }
  p { margin: 0; }
  .list { flex: 1; min-height: 0; margin: var(--sm) 0 0; padding: 0 12px; overflow: auto; }
  .list:focus-visible { outline-offset: -2px; }
  .all { position: relative; }
  .heading, .here, .card { position: absolute; left: 0; right: 0; }
  .heading { display: flex; align-items: center; height: 32px; padding: 0 var(--xs); color: var(--muted); font-size: 12px; font-weight: 650; }
  .here { height: 96px; border-radius: var(--radius-md); background: var(--fill); }
  .card {
    height: 96px;
    padding: 12px 14px;
    overflow: hidden;
    border-radius: var(--radius-md);
    background: var(--panel);
    cursor: pointer;
    transition: background-color var(--fast) ease-out, color var(--fast) ease-out, transform var(--base) var(--out);
  }
  .card:hover { transform: translateY(-2px); }
  .card:active { transform: scale(0.98); }
  /* The colour is the block below, which has to stay under the words. They change in one step, once it is there. */
  .card.current { background: transparent; color: var(--on-fill); transform: none; transition: background-color var(--fast) ease-out, color 0s 80ms, transform var(--base) var(--out); }
  .current :is(.date, .text, .more) { color: inherit; }
  .list:focus-visible .card.selected { outline: 2px solid var(--accent); outline-offset: -2px; }
  .list:focus-visible .card.selected.current { outline-color: var(--on-fill); outline-offset: -4px; }
  .head { display: flex; align-items: baseline; gap: var(--sm); }
  .name { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font-weight: 700; }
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
  .chips { display: flex; align-items: center; gap: var(--xs); margin-top: 6px; overflow: hidden; }
  .chips :global(.chip) { min-width: 0; height: 20px; }
  /* A red tag is close to the card's own colour. */
  .current .chips :global(.chip) { box-shadow: inset 0 0 0 1px var(--on-fill); }
  .more { flex: none; color: var(--muted); font-size: 12px; }
</style>
