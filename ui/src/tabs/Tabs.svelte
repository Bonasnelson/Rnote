<script lang="ts">
  import { tick } from "svelte";
  import { expoOut } from "svelte/easing";
  import Menu from "../menu/Menu.svelte";
  import { isCanvas } from "../canvas/board";
  import { isView } from "../views/logic";
  import { isDraft } from "../drafts/drafts";
  import { isFile } from "../save/outside";
  import { icons } from "../theme/icons";
  import { base, out, pop, slow, still, time } from "../theme/motion";
  import { isTheirs, labels, realPath, type Tabs } from "./tabs";

  let { tabs, root, marked, onopen, onclose, onmove, onplace, onrename, ondelete, onnew }: {
    tabs: Tabs;
    /** The notes folder, for the full path in the tooltip. */
    root: string;
    /** Notes that are not saved. */
    marked: ReadonlySet<string>;
    onopen: (path: string, focus?: boolean) => void;
    onclose: (path: string) => void;
    onmove: (path: string, by: 1 | -1) => void;
    onplace: (path: string, over: string) => void;
    onrename: (path: string) => void;
    ondelete: (path: string) => void;
    onnew: () => void;
  } = $props();

  let strip = $state<HTMLElement>();
  let pill = $state<HTMLElement>();
  let add: HTMLElement;
  let menu = $state.raw<{ path: string; anchor: HTMLElement }>();
  /** The "More tabs" button, while its list is open. */
  let more = $state.raw<HTMLElement>();
  let dragged: string | undefined;
  const items = $derived(labels(tabs.paths));

  // A closed tab fades for a moment, out of the row; it no longer counts.
  const current = () => strip?.querySelector<HTMLElement>('.tab:not([inert]) > [aria-selected="true"]');

  /** A renamed note has a new path, but its tab only changes its words. */
  let renamed = false;
  let count = 0;
  $effect.pre(() => {
    renamed = tabs.paths.length === count;
    count = tabs.paths.length;
  });

  let width = $state(0);
  let before = $state(false);
  let after = $state(false);
  /** Where the row of tabs ends. A tab still on its way may be past it. */
  function end() {
    const last = strip?.querySelector<HTMLElement>(".tab:not([inert]):not(:has(~ .tab:not([inert])))");
    return last ? last.offsetLeft + last.offsetWidth : 0;
  }
  /** Which edges have tabs out of view. */
  function edges() {
    if (!strip) return;
    before = strip.scrollLeft > 0;
    after = strip.scrollLeft + strip.clientWidth < end() - 1;
  }

  /** What the row last showed, to tell a change of tabs from a change of room. */
  let shown: { tabs: Tabs; add: number; pill?: { left: number; width: number } } | undefined;
  let sliding: Animation | undefined;
  let adding: Animation | undefined;
  /** How far a movement still has to go. */
  const away = (el: HTMLElement) => new DOMMatrix(getComputedStyle(el).transform).m41;

  $effect(() => {
    void width;
    const tab = current()?.parentElement;
    const last = shown;
    shown = { tabs, add: add.offsetLeft, pill: tab ? { left: tab.offsetLeft, width: tab.offsetWidth } : undefined };
    edges();

    const moves = last !== undefined && last.tabs !== tabs && !still();
    const by = last ? last.add - shown.add : 0;
    if (by) {
      const from = by + away(add);
      adding?.cancel();
      if (moves) adding = add.animate({ transform: [`translateX(${from}px)`, "none"] }, { duration: base, easing: out });
    }
    if (!strip || !pill || !shown.pill) return;

    // Clear of the faded edges.
    const { left, width: wide } = shown.pill;
    const room = Math.max(0, Math.min(32, (strip.clientWidth - wide) / 2));
    const seen = Math.max(Math.min(strip.scrollLeft, left - room), left + wide + room - strip.clientWidth);
    const to = Math.max(0, Math.min(seen, end() - strip.clientWidth));
    if (to !== strip.scrollLeft) strip.scrollTo({ left: to, behavior: moves ? "smooth" : "instant" });

    // The white pill slides to another tab, and goes along with a tab that moves.
    if (last?.pill?.left === left && last.pill.width === wide) return;
    const from = last?.pill && { left: last.pill.left + away(pill), width: last.pill.width };
    pill.style.left = `${left}px`;
    pill.style.width = `${wide}px`;
    sliding?.cancel();
    if (!moves || !from) return;
    sliding = pill.animate(
      { transform: [`translateX(${from.left - left}px)`, "none"], clipPath: [uncover(wide - from.width), uncover(0)] },
      last.tabs.active === tabs.active ? { duration: base, easing: out } : { duration: slow, easing: getComputedStyle(pill).getPropertyValue("--spring") },
    );
  });

  /** All of a pill but the last `px`. */
  const uncover = (px: number) => `inset(0 ${Math.max(0, px)}px 0 0 round 17px)`;

  /** A tab goes to its new place, and shows its new width as it does. */
  const glide = (_: Element, { from, to }: { from: DOMRect; to: DOMRect }) => ({
    duration: time(base),
    easing: expoOut,
    css: (_t: number, u: number) =>
      `transform: translateX(${(from.left - to.left) * u}px); clip-path: ${uncover((to.width - from.width) * u)}`,
  });

  const grow = (el: Element) => (renamed ? { duration: 0 } : pop(el));

  async function move(path: string, by: 1 | -1) {
    onmove(path, by);
    // Moving an element takes its focus away.
    await tick();
    current()?.focus({ preventScroll: true });
  }

  function drag(event: PointerEvent) {
    if (!dragged || !strip) return;
    if (!(event.buttons & 1)) return void (dragged = undefined);
    // The places in the row count, not the tabs still on their way to them.
    const x = event.clientX - strip.getBoundingClientRect().left + strip.scrollLeft;
    const places = [...strip.querySelectorAll<HTMLElement>(".tab:not([inert])")];
    const over = tabs.paths[places.findIndex((tab) => x >= tab.offsetLeft && x < tab.offsetLeft + tab.offsetWidth)];
    if (!over || over === dragged) return;
    onplace(dragged, over);
    // As in a browser, the tab being dragged is the one shown.
    onopen(dragged);
  }

  async function onkeydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.shiftKey) return;
    const count = tabs.paths.length;
    const at = tabs.paths.indexOf(tabs.active!);
    const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: count - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    onopen(tabs.paths[(to + count) % count]!, false);
    await tick();
    current()?.focus({ preventScroll: true });
  }
</script>

<svelte:window onpointermove={drag} onpointerup={() => (dragged = undefined)} />

<div class="row">
{#if items.length}
  <!-- svelte-ignore a11y_interactive_supports_focus (the tabs take focus) -->
  <div
    class={["strip", { before, after }]}
    role="tablist"
    aria-label="Open notes"
    data-tauri-drag-region="false"
    bind:this={strip}
    bind:clientWidth={width}
    {onkeydown}
    onscroll={edges}
    onwheel={(event) => (strip!.scrollLeft += event.deltaY)}
  >
    <div class="pill" hidden={!tabs.active} bind:this={pill}></div>
    {#each items as item (item.path)}
      <!-- svelte-ignore a11y_no_static_element_interactions (middle click adds to the buttons) -->
      <div
        class={["tab", { active: item.path === tabs.active }]}
        in:grow
        out:grow
        animate:glide
        onmousedown={(event) => event.button === 1 && event.preventDefault()}
        onauxclick={(event) => event.button === 1 && onclose(item.path)}
      >
        <button
          class="name"
          role="tab"
          aria-selected={item.path === tabs.active}
          tabindex={item.path === tabs.active ? 0 : -1}
          title={isDraft(item.path) ? item.name : isFile(item.path) ? realPath(item.path) : `${root}\\${realPath(item.path).replaceAll("/", "\\")}`}
          onpointerdown={(event) => event.button === 0 && (dragged = item.path)}
          onclick={() => onopen(item.path)}
          oncontextmenu={(event) => {
            event.preventDefault();
            menu = { path: item.path, anchor: event.currentTarget };
          }}
        >
          {#if marked.has(item.path)}<span class="mark">{@html icons.warning}</span>{/if}
          <span class="text">{item.name}</span>
          {#if item.folder}<span class="folder">{item.folder}</span>{/if}
          {#if marked.has(item.path)}<span class="said">, not saved</span>{/if}
        </button>
        <button
          class="close"
          tabindex="-1"
          aria-label="Close {item.name}"
          title="Close (Ctrl+W)"
          onclick={() => onclose(item.path)}>{@html icons.dismiss}</button
        >
      </div>
    {/each}
  </div>
  {#if before || after}
    <button
      class="more"
      in:pop
      aria-haspopup="dialog"
      aria-expanded={more !== undefined}
      aria-label="More tabs"
      title="More tabs"
      onclick={(event) => (more = event.currentTarget)}>{@html icons.chevronDown}</button
    >
  {/if}
{/if}
  <button class="round" bind:this={add} aria-label="New note" title="New note (Ctrl+N)" onclick={onnew}>{@html icons.add}</button>
</div>

{#if more}
  <Menu
    heading="More tabs"
    anchor={more}
    commands={items.map((item) => ({
      label: marked.has(item.path) ? `${item.name}, not saved` : item.name,
      keys: item.folder,
      current: item.path === tabs.active,
      run: () => onopen(item.path),
    }))}
    onclose={() => (more = undefined)}
  />
{/if}

{#if menu !== undefined}
  {const path = $derived(menu.path)}
  <Menu
    heading={items.find((item) => item.path === path)?.name}
    anchor={menu.anchor}
    commands={[
      { label: "Close", keys: "Ctrl+W", run: () => onclose(path) },
      { label: "Move left", run: () => move(path, -1) },
      { label: "Move right", run: () => move(path, 1) },
      // A draft has no file, "theirs" is only a view of one, and a single file is not the folder's to change.
      ...(isDraft(path) || isTheirs(path) || isFile(path) || isCanvas(path) || isView(path) ? [] : [
        { label: "Rename", gap: true, keys: "F2", run: () => onrename(path) },
        { label: "Delete", keys: "Ctrl+Shift+Delete", run: () => ondelete(path) },
      ]),
    ]}
    onclose={() => (menu = undefined)}
  />
{/if}

<style>
  /* The room at the end is always there to take the window by. */
  .row { display: flex; align-items: center; gap: var(--sm); padding-right: var(--xxl); }
  .more { display: grid; flex: none; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; }
  .more :global(svg) { width: 16px; height: 16px; fill: currentColor; transition: transform var(--base) var(--out); }
  .more[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  /* The faded edge says there are more tabs; the padding keeps the current one clear of it. */
  .strip {
    --before: 0px;
    --after: 0px;
    position: relative;
    isolation: isolate;
    display: flex;
    flex: 0 1 auto;
    gap: var(--xs);
    min-width: 0;
    overflow-x: auto;
    scrollbar-width: none;
    mask-image: linear-gradient(to right, transparent, black var(--before), black calc(100% - var(--after)), transparent);
  }
  .before { --before: var(--xl); }
  .after { --after: var(--xl); }
  /* Over the grounds of the other tabs and under every name. */
  .pill { position: absolute; z-index: -1; top: 0; left: 0; height: 34px; border-radius: var(--radius-pill); background: var(--pill); }
  .tab {
    position: relative;
    display: flex;
    flex: 0 1 200px;
    width: 200px;
    align-items: center;
    min-width: 112px;
    height: 34px;
    padding-right: 5px;
    border-radius: var(--radius-pill);
    color: var(--muted);
    user-select: none;
  }
  .tab:not(.active)::before { content: ""; position: absolute; z-index: -2; inset: 0; border-radius: inherit; background: var(--glass-fill); }
  .tab:not(.active):hover { color: var(--text); }
  .tab.active { color: var(--on-pill); font-weight: 650; }
  /* Closed: the pill has already gone to another tab. */
  .tab:global([inert]) { color: var(--muted); }
  /* The colour fades here: a tab with a transition of its own keeps its room in the row while it closes. */
  .tab > button { background: transparent; color: inherit; transition: background-color var(--fast) ease-out, color var(--base) ease-out, transform var(--fast) var(--out); }
  .tab > .close:hover { background: color-mix(in srgb, currentColor 20%, transparent); }
  .name { display: flex; flex: 1; align-items: center; gap: var(--xs); min-width: 0; height: 100%; padding-right: var(--xs); border-radius: var(--radius-pill); }
  .name:focus-visible { outline-offset: -3px; }
  .active .name:focus-visible { outline-color: var(--on-pill); }
  .text, .folder { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .folder { flex-shrink: 2; font-weight: 400; }
  .close { display: grid; flex: none; place-items: center; width: 24px; height: 24px; min-height: 0; padding: 0; border-radius: 50%; }
  .mark, .close :global(svg), .mark :global(svg) { display: flex; flex: none; width: 16px; height: 16px; fill: currentColor; }
  .tab:not(.active) .mark { color: var(--error); }
  /* One short tab fits beside the window's buttons; Ctrl+N and the menu still make a note. */
  @media (max-width: 499px) {
    .row { gap: 0; padding-right: var(--lg); }
    .strip ~ .round { display: none; }
    .before { --before: var(--sm); }
    .after { --after: var(--sm); }
    .tab { min-width: 72px; }
    .name { padding-left: var(--sm); }
  }
</style>
