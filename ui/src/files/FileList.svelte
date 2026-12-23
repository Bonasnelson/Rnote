<script lang="ts">
  import { untrack } from "svelte";
  import { icons } from "../theme/icons";
  import type { Library } from "./library";
  import { ROW, rows, shown, step } from "./tree";

  let { library, current, selected = $bindable(), expanded = $bindable(), onopen, onnew, onchoose, onretry }: {
    library: Library;
    current?: string;
    selected: string;
    expanded: Set<string>;
    onopen: (path: string) => void;
    onnew: () => void;
    onchoose: () => void;
    onretry: () => void;
  } = $props();

  let scroller = $state<HTMLElement>();
  let top = $state(0);
  let height = $state(0);

  const all = $derived(rows(library.entries, expanded));
  const at = $derived(all.findIndex((row) => row.path === selected));
  const range = $derived(shown(all.length, top, height));

  function act({ index, toggle, open }: NonNullable<ReturnType<typeof step>>) {
    const row = all[index];
    if (!row) return;
    selected = row.path;
    if (toggle) {
      const next = new Set(expanded);
      if (!next.delete(row.path)) next.add(row.path);
      expanded = next;
    }
    if (open) onopen(row.path);
    if (!scroller) return;
    if (index * ROW < scroller.scrollTop) scroller.scrollTop = index * ROW;
    else if ((index + 1) * ROW > scroller.scrollTop + height) scroller.scrollTop = (index + 1) * ROW - height;
  }

  // Coming from the start screen, focus would be nowhere.
  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body) element.focus();
    });

  function onkeydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.shiftKey) return;
    const result = step(all, at, event.key);
    if (!result) return;
    event.preventDefault();
    act(result);
  }
</script>

<div class="files">
  {#if library.status === "reading"}
    <p class="empty">Reading folder…</p>
  {:else if library.status === "unreadable"}
    <p class="problem" role="alert">{@html icons.warning}Can't read this folder. {library.reason}</p>
    <button class="action" {@attach claim} onclick={onchoose}>Choose another</button>
  {:else}
    {#if library.status === "lost"}
      <p class="problem" role="alert">{@html icons.warning}Can't reach the notes folder. {library.reason}</p>
      <div class="buttons">
        <button class="action" onclick={onretry}>Try again</button>
        <button class="action" onclick={onchoose}>Choose another</button>
      </div>
    {/if}
    {#if !library.entries.length}
      <p class="empty">This folder has no notes.</p>
      <button class="action primary" {@attach claim} onclick={onnew}>New note</button>
    {:else}
      <div
        class="tree"
        role="tree"
        aria-label="Notes"
        tabindex="0"
        {@attach claim}
        aria-activedescendant={at >= range.start && at < range.end ? `row-${at}` : undefined}
        bind:this={scroller}
        bind:clientHeight={height}
        onscroll={(event) => (top = event.currentTarget.scrollTop)}
        onfocus={() => at < 0 && (selected = current ?? all[0]?.path ?? "")}
        {onkeydown}
      >
        <div class="all" style:height="{all.length * ROW}px">
          {#each all.slice(range.start, range.end) as row, i (row.path)}
            {const index = $derived(range.start + i)}
            <!-- svelte-ignore a11y_click_events_have_key_events (the tree takes the keys) -->
            <div
              id="row-{index}"
              class={["row", { selected: index === at, current: row.path === current }]}
              role="treeitem"
              tabindex="-1"
              aria-level={row.depth + 1}
              aria-posinset={row.pos}
              aria-setsize={row.size}
              aria-expanded={row.kind === "folder" ? row.open : undefined}
              aria-selected={index === at}
              aria-current={row.path === current ? "page" : undefined}
              title={row.name}
              style:top="{index * ROW}px"
              style:padding-left="{row.depth * 16 + 4}px"
              onmousedown={(event) => event.preventDefault()}
              onclick={() => {
                scroller?.focus();
                act({ index, toggle: row.kind === "folder" || undefined, open: row.kind === "note" || undefined });
              }}
            >
              <span class="icon" aria-hidden="true">
                {#if row.kind === "folder"}{@html row.open ? icons.chevronDown : icons.chevronRight}{/if}
              </span>
              <span class="name">{row.name}</span>
            </div>
          {/each}
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .files { display: flex; flex-direction: column; align-items: flex-start; gap: var(--sm); height: 100%; }
  p { margin: 0; }
  .empty { color: var(--muted); }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sm); }
  .tree { flex: 1; align-self: stretch; min-height: 0; overflow: auto; }
  .tree:focus-visible { outline-offset: -2px; }
  .all { position: relative; }
  .row {
    position: absolute;
    left: 0;
    right: 0;
    display: flex;
    align-items: center;
    gap: var(--xs);
    height: 28px;
    padding-right: var(--sm);
    border-radius: var(--radius-sm);
  }
  .row:hover { background: var(--surface); }
  .row.current { background: var(--wash); font-weight: 650; }
  .tree:focus-visible .row.selected { outline: 2px solid var(--accent); outline-offset: -2px; }
  .icon { flex: none; display: flex; width: 16px; }
  .icon :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .name { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
