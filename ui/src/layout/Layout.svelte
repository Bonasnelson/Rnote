<script lang="ts">
  import { onMount, tick, type Snippet } from "svelte";
  import { cubicOut } from "svelte/easing";
  import { chord, nextZone, zones, type Zone } from "../keys";
  import { icons } from "../theme/icons";
  import { base, slow, time } from "../theme/motion";
  import { docked, initial, resize, toggle, type Panel } from "./panels";

  let { tabs, tools, list, note, margin, status }: {
    tabs?: Snippet;
    /** Buttons at the right end of the title bar. */
    tools?: Snippet;
    list: Snippet;
    note: Snippet;
    /** Left out until links are counted: then there is no margin, and its button is off. */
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
    // Not a tab on its way out.
    tabs: '.tab:not([inert]) > [aria-selected="true"]',
    list: '[role="tree"]',
    cards: '[role="combobox"], [role="listbox"]',
    toolbar: '[tabindex="0"]',
    problem: "button",
    note: ".preview, .cm-content",
    margin: "button",
  };
  const zone = (name: Zone) => app.querySelector<HTMLElement>(`[data-zone="${name}"]:not([inert], [inert] *)`);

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

  const listOpen = $derived(listDocked || panels.over === "list");
  const marginOpen = $derived(!!margin && (marginDocked || panels.over === "margin"));
  const isOpen = (panel: Panel) => (panel === "list" ? listOpen : marginOpen);

  /** The panels rise one after another, once, when the app starts. */
  let starting = $state(true);
  onMount(() => {
    const done = setTimeout(() => (starting = false), 900);
    return () => clearTimeout(done);
  });

  /** A panel slides in from its edge; one beside the page makes its room as it comes. */
  function slide(el: HTMLElement, { side }: { side: "left" | "right" }, { direction }: { direction?: string } = {}) {
    // From the element: a panel being closed is no longer docked, but is still where it was.
    const over = el.classList.contains("over");
    const wide = el.offsetWidth + 8;
    const sign = side === "left" ? -1 : 1;
    return () => ({
      // At the start the panels already rise.
      duration: starting ? 0 : time(direction === "out" ? base : slow),
      easing: cubicOut,
      css: (t: number, u: number) =>
        over
          ? `opacity: ${t}; transform: translateX(${sign * u * 40}px)`
          : `opacity: ${t}; margin-${side}: ${-u * wide}px`,
    });
  }

  /** The list takes the focus on its tree, the margin on its first link. */
  function enter(panel: Panel, el: HTMLElement) {
    if (panel === "margin") focusZone("margin");
    else (el.querySelector<HTMLElement>('[role="tree"]') ?? el).focus();
  }

  export async function flip(panel: Panel) {
    panels = toggle(panels, panel, width);
    await tick();
    const el = panel === "list" ? listEl : marginEl;
    // A panel on its way out is still there for a moment.
    if (el && isOpen(panel)) enter(panel, el);
    else focusZone("note");
  }

  /** Open and focus a panel; if focus is already in it, close it. */
  export async function show(panel: Panel) {
    const el = panel === "list" ? listEl : marginEl;
    if (!el || !isOpen(panel) || el.contains(document.activeElement)) await flip(panel);
    else enter(panel, el);
  }

  /** Opens a panel if it is closed, and leaves an open one as it is. */
  export async function reveal(panel: Panel) {
    if (!isOpen(panel)) await flip(panel);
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

<div class={["app", { starting }]} bind:this={app}>
  <header data-tauri-drag-region="deep">
    <button class="round" aria-label="Notes" title="Notes (Ctrl+Shift+E)" aria-expanded={listOpen} onclick={() => flip("list")}>{@html icons.panelLeft}</button>
    <div class="tabs" data-zone="tabs">{@render tabs?.()}</div>
    {@render tools?.()}
    <!-- Always there, so the row of tabs keeps its width from note to note. -->
    <button class="round" aria-label="Links and graph" title="Links and graph (Ctrl+Shift+M)" aria-expanded={marginOpen} disabled={!margin} onclick={() => flip("margin")}>{@html icons.panelRight}</button>
  </header>
  <div class="body">
    {#if listOpen}
      <nav class={["list", { over: !listDocked }]} data-zone="list" aria-label="Notes" tabindex="-1" bind:this={listEl} transition:slide={{ side: "left" }}>
        {@render list()}
      </nav>
    {/if}
    <section class="sheet">
      <main data-zone="note" tabindex="-1" bind:this={noteEl}>{@render note()}</main>
      <footer>{@render status?.()}</footer>
    </section>
    {#if margin && marginOpen}
      <aside class={["margin", { over: !marginDocked }]} data-zone="margin" aria-label="Links and graph" tabindex="-1" bind:this={marginEl} transition:slide={{ side: "right" }}>
        {@render margin()}
      </aside>
    {/if}
  </div>
</div>

<style>
  .app { display: flex; flex-direction: column; height: 100vh; padding: 0 var(--sm) var(--sm); }
  /* The window buttons sit over the right end: three of 40px, less the app's 8px side padding. */
  header { display: flex; flex: none; align-items: center; gap: var(--sm); height: 48px; padding-right: 112px; }
  .tabs { flex: 1; min-width: 0; }
  header :global(.round) { display: grid; flex: none; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: var(--glass-fill); }
  header :global(.round:hover:enabled) { background: var(--border); }
  header :global(.round svg) { width: 16px; height: 16px; fill: currentColor; }
  .body { position: relative; display: flex; flex: 1; gap: var(--sm); min-height: 0; }
  nav, aside { flex: none; border-radius: var(--radius-lg); }
  /* The folders and the cards beside them, each a panel of its own width. */
  .list { display: flex; gap: var(--sm); max-width: 100%; }
  .list > :global(.glass) { flex-shrink: 1; min-width: 0; }
  .margin { display: flex; flex-direction: column; gap: var(--sm); width: 280px; }
  .sheet { display: flex; flex: 1; flex-direction: column; min-width: 0; overflow: hidden; border-radius: var(--radius-lg); background: var(--surface); box-shadow: inset 0 0 0 1px var(--rim); }
  main { position: relative; z-index: 0; flex: 1; min-height: 0; overflow: auto; border-radius: var(--radius-lg); }
  nav:focus-visible, aside:focus-visible, main:focus-visible { outline-offset: -2px; }
  /* Over the page nothing shows through. */
  .over { --glass-fill: var(--glass); position: absolute; z-index: 1; top: 0; bottom: 0; }
  .over > :global(.glass) { box-shadow: inset 0 0 0 1px var(--rim), var(--shadow); }
  .list.over { left: 0; }
  .margin.over { right: 0; }
  footer { display: flex; flex: none; align-items: center; gap: var(--md); height: 32px; padding: 0 var(--md); font-size: 12px; color: var(--muted); }

  .starting header, .starting nav > :global(*), .starting .sheet, .starting aside > :global(*) { animation: rise 560ms var(--out) backwards; }
  .starting nav > :global(:nth-child(2)) { animation-delay: 60ms; }
  .starting .sheet { animation-delay: 120ms; }
  .starting aside > :global(*) { animation-delay: 180ms; }
  .starting aside > :global(:nth-child(2)) { animation-delay: 240ms; }
  @keyframes rise { from { opacity: 0; transform: translateY(28px) scale(0.98); } }
</style>
