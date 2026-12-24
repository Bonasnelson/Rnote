<script lang="ts">
  import { untrack } from "svelte";
  import { nameOf } from "../start/shell";
  import { icons } from "../theme/icons";
  import { arrive, glide, leave } from "./glide";
  import type { Library } from "./library";
  import { idsFor, ROW, rows, shown, step } from "./tree";

  let { library, folder, expanded = $bindable(), onpick }: {
    library: Library;
    /** The folder whose cards show; "" is "All notes", undefined none, as while a tag is chosen. */
    folder?: string;
    expanded: Set<string>;
    onpick: (path: string) => void;
  } = $props();

  let scroller = $state<HTMLElement>();
  let top = $state(0);
  let height = $state(0);

  const all = $derived(rows(library.entries, expanded));
  const at = $derived(all.findIndex((row) => row.path === folder));
  const range = $derived(shown(all.length, top, height));
  /** The colour behind the current row: at most one, which moves from row to row. */
  const here = $derived(at < 0 ? [] : [at]);
  const idOf = idsFor("row");

  /** Rows unfold when the tree changes. Those met by scrolling are simply there. */
  const wave = { on: true };
  $effect.pre(() => {
    void all;
    wave.on = true;
  });

  function act({ index, toggle }: NonNullable<ReturnType<typeof step>>) {
    const row = all[index];
    if (!row) return;
    onpick(row.path);
    if (toggle) {
      const next = new Set(expanded);
      if (!next.delete(row.path)) next.add(row.path);
      expanded = next;
    }
    if (!scroller) return;
    if (index * ROW < scroller.scrollTop) scroller.scrollTop = index * ROW;
    else if ((index + 1) * ROW > scroller.scrollTop + height) scroller.scrollTop = (index + 1) * ROW - height;
  }

  // Coming from the start screen, focus would be nowhere. With no note, "Create" takes it.
  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body && library.entries.some((e) => e.kind === "note")) element.focus();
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
  <h2 title={library.path}>Notepads <span>{nameOf(library.path)}</span></h2>
  {#if library.status === "reading"}
    <p class="empty">Reading folder…</p>
  <!-- A folder that cannot be read says so on the page, not here too. -->
  {:else if library.status !== "unreadable"}
    <div
      class="tree"
      role="tree"
      aria-label="Folders"
      tabindex="0"
      {@attach claim}
      aria-activedescendant={at >= range.start && at < range.end ? idOf(all[at]!.path) : undefined}
      bind:this={scroller}
      bind:clientHeight={height}
      onscroll={(event) => {
        wave.on = false;
        top = event.currentTarget.scrollTop;
      }}
      {onkeydown}
    >
      <div class="all" style:height="{all.length * ROW}px">
        {#each here as index ("here")}
          <div class="here" style:top="{index * ROW}px" animate:glide in:leave out:leave></div>
        {/each}
        {#each all.slice(range.start, range.end) as row, i (row.path)}
          {const index = $derived(range.start + i)}
          <!-- svelte-ignore a11y_click_events_have_key_events (the tree takes the keys) -->
          <div
            id={idOf(row.path)}
            class={["row", { current: index === at }]}
            role="treeitem"
            tabindex="-1"
            aria-level={row.depth + 1}
            aria-posinset={row.pos}
            aria-setsize={row.size}
            aria-expanded={row.folds ? row.open : undefined}
            aria-selected={index === at}
            title={row.name}
            style:top="{index * ROW}px"
            style:padding-left="{row.depth * 16 + 8}px"
            animate:glide
            in:arrive={{ on: wave.on, turn: index - at, by: -ROW / 2 }}
            out:leave={{ on: wave.on }}
            onmousedown={(event) => event.preventDefault()}
            onclick={() => {
              scroller?.focus();
              act({ index, toggle: row.folds || undefined });
            }}
          >
            <span class="icon" aria-hidden="true">{@html row.path ? icons.folder : icons.app}</span>
            <span class="name">{row.name}</span>
            {#if row.folds}<span class={["icon", "fold", { open: row.open }]} aria-hidden="true">{@html icons.chevronRight}</span>{/if}
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .files { display: flex; flex: 1; flex-direction: column; align-items: flex-start; gap: var(--sm); min-height: 0; }
  p { margin: 0; }
  h2 span { margin-left: var(--xs); color: var(--muted); font-weight: 500; }
  h2 { max-width: 100%; margin: 0; padding: 0 var(--sm); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .empty { padding: 0 var(--sm); color: var(--muted); }
  .tree { flex: 1; align-self: stretch; min-height: 0; overflow: auto; }
  .tree:focus-visible { outline-offset: -2px; }
  /* The current row carries the ring; the column is ringed only when there is no such row. */
  .tree:focus-visible:has(.row.current) { outline: none; }
  .all { position: relative; }
  .here, .row { position: absolute; left: 0; right: 0; height: 28px; border-radius: var(--radius-sm); }
  .here { background: var(--wash); }
  .row {
    display: flex;
    align-items: center;
    gap: var(--sm);
    padding-right: var(--sm);
    cursor: pointer;
    transition: background-color var(--fast) ease-out, color var(--fast) ease-out;
  }
  .row:hover { background: var(--panel); }
  .row.current { background: transparent; color: var(--accent); font-weight: 650; }
  .tree:focus-visible .row.current { outline: 2px solid var(--accent); outline-offset: -2px; }
  .icon { flex: none; display: flex; width: 16px; color: var(--muted); }
  .current .icon { color: inherit; }
  .fold { transition: transform var(--base) var(--out); }
  .fold.open { transform: rotate(90deg); }
  .icon :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .name { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
