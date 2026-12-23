<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { docked, initial, resize, toggle, type Panel } from "./panels";

  let { tabs, list, note, margin, status }: {
    tabs?: Snippet;
    list: Snippet;
    note: Snippet;
    margin: Snippet;
    status?: Snippet;
  } = $props();

  let width = $state(window.innerWidth);
  let panels = $state.raw(initial);
  let listEl = $state<HTMLElement>();
  let marginEl = $state<HTMLElement>();
  let noteEl = $state<HTMLElement>();

  const listDocked = $derived(docked(panels, "list", width));
  const marginDocked = $derived(docked(panels, "margin", width));

  export async function flip(panel: Panel) {
    panels = toggle(panels, panel, width);
    await tick();
    const el = panel === "list" ? listEl : marginEl;
    if (el) (el.querySelector<HTMLElement>('[role="tree"]') ?? el).focus();
    else noteEl?.focus();
  }

  /** Open and focus a panel; if focus is already in it, close it. */
  export async function show(panel: Panel) {
    const el = panel === "list" ? listEl : marginEl;
    if (!el || el.contains(document.activeElement)) await flip(panel);
    else (el.querySelector<HTMLElement>('[role="tree"]') ?? el).focus();
  }

  /** Puts away a panel that is over the page. */
  export function dismiss() {
    if (panels.over) panels = { ...panels, over: null };
  }

  function onresize() {
    width = window.innerWidth;
    panels = resize(panels, width);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !panels.over || event.defaultPrevented) return;
    // A dialog is above the panel, so Esc is for the dialog.
    if ((event.target as Element).closest?.("dialog")) return;
    panels = { ...panels, over: null };
    noteEl?.focus();
  }
</script>

<svelte:window {onresize} {onkeydown} />

<div class="app">
  <div class="tabs">{@render tabs?.()}</div>
  <div class="body">
    {#if listDocked || panels.over === "list"}
      <nav class={["list", { over: !listDocked }]} aria-label="Notes" tabindex="-1" bind:this={listEl}>
        {@render list()}
      </nav>
    {/if}
    <main tabindex="-1" bind:this={noteEl}>{@render note()}</main>
    {#if marginDocked || panels.over === "margin"}
      <aside class={["margin", { over: !marginDocked }]} aria-label="Links and graph" tabindex="-1" bind:this={marginEl}>
        {@render margin()}
      </aside>
    {/if}
  </div>
  <footer>
    <div class="state">{@render status?.()}</div>
    {#if !listDocked}
      <button aria-expanded={panels.over === "list"} onclick={() => flip("list")}>Notes</button>
    {/if}
    {#if !marginDocked}
      <button aria-expanded={panels.over === "margin"} onclick={() => flip("margin")}>Links and graph</button>
    {/if}
  </footer>
</div>

<style>
  .app { display: flex; flex-direction: column; height: 100vh; }
  .tabs { background: var(--panel); }
  .body { position: relative; display: flex; flex: 1; min-height: 0; }
  nav, aside { flex: none; overflow: auto; background: var(--panel); }
  .list { width: 220px; padding: var(--sm); border-right: 1px solid var(--border); }
  .margin { width: 280px; padding: var(--md); background: var(--surface); }
  main { flex: 1; min-width: 0; overflow: auto; }
  nav:focus-visible, aside:focus-visible, main:focus-visible { outline-offset: -2px; }
  .over { position: absolute; top: 0; bottom: 0; box-shadow: var(--shadow); animation: enter 200ms ease-out; }
  .list.over { left: 0; }
  .margin.over { right: 0; }
  @keyframes enter { from { opacity: 0; transform: translateY(4px); } }
  footer {
    display: flex;
    align-items: center;
    gap: var(--sm);
    height: 28px;
    padding: 0 var(--sm);
    border-top: 1px solid var(--border);
    font-size: 12px;
    color: var(--muted);
  }
  .state { flex: 1; display: flex; gap: var(--md); }
</style>
