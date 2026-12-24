<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { chord, nextZone, zones, type Zone } from "../keys";
  import { docked, initial, resize, toggle, type Panel } from "./panels";

  let { tabs, list, note, margin, status }: {
    tabs?: Snippet;
    list: Snippet;
    note: Snippet;
    /** Left out until links are counted: then there is no margin and no button for it. */
    margin?: Snippet;
    status?: Snippet;
  } = $props();

  let width = $state(window.innerWidth);
  let panels = $state.raw(initial);
  let listEl = $state<HTMLElement>();
  let marginEl = $state<HTMLElement>();
  let noteEl = $state<HTMLElement>();
  let app: HTMLElement;

  // What takes focus inside an area; without it the area itself does.
  const inside: Record<Zone, string> = {
    tabs: '[aria-selected="true"]',
    list: '[role="tree"]',
    cards: '[role="combobox"], [role="listbox"]',
    toolbar: '[tabindex="0"]',
    problem: "button",
    note: ".cm-content",
    margin: "button",
  };
  const zone = (name: Zone) => app.querySelector<HTMLElement>(`[data-zone="${name}"]`);

  export function focusZone(name: Zone) {
    const el = zone(name);
    const target = el?.querySelector<HTMLElement>(inside[name]);
    target?.focus();
    // A hidden note cannot take focus.
    if (!target || document.activeElement !== target) el?.focus();
  }

  /** F6 and Shift+F6. */
  export function cycle(by: 1 | -1) {
    const present = zones.filter((name) => (name === "tabs" ? zone(name)?.querySelector(inside.tabs) : zone(name)));
    const from = document.activeElement?.closest<HTMLElement>("[data-zone]")?.dataset.zone;
    const next = nextZone(present, from, by);
    if (next) focusZone(next);
  }

  const listDocked = $derived(docked(panels, "list", width));
  const marginDocked = $derived(docked(panels, "margin", width));

  /** The list takes the focus on its tree, the margin on its first link. */
  function enter(panel: Panel, el: HTMLElement) {
    if (panel === "margin") focusZone("margin");
    else (el.querySelector<HTMLElement>('[role="tree"]') ?? el).focus();
  }

  export async function flip(panel: Panel) {
    panels = toggle(panels, panel, width);
    await tick();
    const el = panel === "list" ? listEl : marginEl;
    if (el) enter(panel, el);
    else focusZone("note");
  }

  /** Open and focus a panel; if focus is already in it, close it. */
  export async function show(panel: Panel) {
    const el = panel === "list" ? listEl : marginEl;
    if (!el || el.contains(document.activeElement)) await flip(panel);
    else enter(panel, el);
  }

  /** Opens a panel if it is closed, and leaves an open one as it is. */
  export async function reveal(panel: Panel) {
    if (!(panel === "list" ? listEl : marginEl)) await flip(panel);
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
    // A dialog is above the panel, so its keys are for the dialog.
    if (event.defaultPrevented || (event.target as Element).closest?.("dialog")) return;
    const pressed = chord(event);
    if (pressed === "F6" || pressed === "Shift+F6") {
      event.preventDefault();
      return cycle(event.shiftKey ? -1 : 1);
    }
    if (event.key !== "Escape" || !panels.over) return;
    panels = { ...panels, over: null };
    focusZone("note");
  }
</script>

<svelte:window {onresize} {onkeydown} />

<div class="app" bind:this={app}>
  <div class="tabs" data-zone="tabs">{@render tabs?.()}</div>
  <div class="body">
    {#if listDocked || panels.over === "list"}
      <nav class={["list", { over: !listDocked }]} data-zone="list" aria-label="Notes" tabindex="-1" bind:this={listEl}>
        {@render list()}
      </nav>
    {/if}
    <main data-zone="note" tabindex="-1" bind:this={noteEl}>{@render note()}</main>
    {#if margin && (marginDocked || panels.over === "margin")}
      <aside class={["margin", { over: !marginDocked }]} data-zone="margin" aria-label="Links and graph" tabindex="-1" bind:this={marginEl}>
        {@render margin()}
      </aside>
    {/if}
  </div>
  <footer>
    {#if !listDocked}
      <button aria-expanded={panels.over === "list"} onclick={() => flip("list")}>Notes</button>
    {/if}
    <div class="state">{@render status?.()}</div>
    {#if margin && !marginDocked}
      <button aria-expanded={panels.over === "margin"} onclick={() => flip("margin")}>Links and graph</button>
    {/if}
  </footer>
</div>

<style>
  .app { display: flex; flex-direction: column; height: 100vh; }
  .tabs { background: var(--panel); }
  .body { position: relative; display: flex; flex: 1; min-height: 0; }
  nav, aside { flex: none; overflow: auto; background: var(--panel); }
  /* The folders and the cards beside them, each with its own width. */
  .list { display: flex; max-width: 100%; overflow: hidden; }
  .margin { width: 280px; padding: var(--md); background: var(--surface); }
  main { position: relative; z-index: 0; flex: 1; min-width: 0; overflow: auto; }
  nav:focus-visible, aside:focus-visible, main:focus-visible { outline-offset: -2px; }
  .over { position: absolute; z-index: 1; top: 0; bottom: 0; box-shadow: var(--shadow); animation: enter 200ms ease-out; }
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
  /* `global` also reaches the buttons the status snippet brings. No outline; the open one is filled. */
  footer :global(button) { border-color: transparent; }
  footer :global(button[aria-expanded="true"]) { background: var(--wash); }
  .state { flex: 1; display: flex; align-items: center; gap: var(--md); }
</style>
