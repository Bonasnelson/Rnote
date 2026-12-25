<!-- A dashboard: saved views as widgets, added, removed and put in order. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { WidgetKind } from "../../../contract/types/WidgetKind";
  import type { Widget } from "../../../contract/types/Widget";
  import type { Engine } from "../engine/engine";
  import { icons } from "../theme/icons";
  import type { ViewStore } from "./store";
  import View from "./View.svelte";

  let { engine, store, name, typesVersion, onopen, onset, ondelete }: {
    engine: Engine;
    store: ViewStore;
    name: string;
    typesVersion: string;
    onopen: (path: string) => void;
    onset: (path: string, property: string, value: string | null) => Promise<string | null>;
    ondelete: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  const views = store.state;
  const board = $derived($views.dashboards.find((one) => one.name === name));
  onMount(() => void store.load());

  const kinds: [WidgetKind, string][] = [["view", "The notes"], ["count", "How many"], ["chart", "Chart by group"]];
  let wanted = $state("");
  let kind = $state<WidgetKind>("view");
  const chosen = $derived($views.views.some((one) => one.name === wanted) ? wanted : ($views.views[0]?.name ?? ""));

  const change = (edit: (widgets: Widget[]) => Widget[]) =>
    store.changeBoards((all) => all.map((one) => (one.name === name ? { ...one, widgets: edit(one.widgets) } : one)));

  /** One key to a widget, the same wherever it stands, so that moving it does not read its view again. */
  const keys = $derived.by(() => {
    const seen = new Map<string, number>();
    return (board?.widgets ?? []).map((widget) => {
      const id = `${widget.view} ${widget.kind}`;
      seen.set(id, (seen.get(id) ?? 0) + 1);
      return `${id} ${seen.get(id)}`;
    });
  });

  async function swap(at: number, by: number, button: HTMLButtonElement) {
    await change((widgets) => {
      const next = [...widgets];
      [next[at], next[at + by]] = [next[at + by]!, next[at]!];
      return next;
    });
    await tick();
    // The focus goes with the widget: to the other arrow when this one has reached the end.
    (button.disabled ? button.parentElement?.querySelector<HTMLButtonElement>("button:not(:disabled)") : button)?.focus();
  }
</script>

<div class="dashboard">
  <h1 title={name}>{name}</h1>

  {#if $views.problem}
    <p class="problem" role="alert">{@html icons.warning}<span>The saved views cannot be read, so nothing is changed: {$views.problem}</span></p>
  {:else if $views.status === "failed"}
    <p class="problem" role="alert">{@html icons.warning}<span>{$views.error}</span></p>
  {:else if !board}
    <p class="note">{$views.status === "loading" ? "Opening…" : `There is no dashboard named “${name}”. Close this tab.`}</p>
  {:else}
    {#if $views.conflict}
      <div class="bar" role="alert">
        {@html icons.warning}<span>The saved views were changed outside RNotes.</span>
        <button class="action" onclick={() => void store.useTheirs()}>Use theirs</button>
        <button class="action" onclick={() => void store.keepMine()}>Keep mine</button>
      </div>
    {/if}
    <form class="tools" onsubmit={(event) => (event.preventDefault(), chosen && change((widgets) => [...widgets, { view: chosen, kind }]))}>
      <label>View <select value={chosen} onchange={(event) => (wanted = event.currentTarget.value)}>
        {#each $views.views as one (one.name)}<option value={one.name}>{one.name}</option>{/each}
      </select></label>
      <label>Show <select bind:value={kind}>
        {#each kinds as [value, label] (value)}<option {value}>{label}</option>{/each}
      </select></label>
      <button class="action primary" disabled={!chosen}>Add widget</button>
      <span class="space"></span>
      <button type="button" class="quiet" onclick={ondelete}>Delete dashboard</button>
    </form>
    {#if $views.error}<p class="problem" role="alert">{@html icons.warning}<span>{$views.error}</span></p>{/if}

    <div class="scroll">
      {#if !board.widgets.length}
        <p class="note">{$views.views.length ? "No widgets yet. Pick a view above and add it." : "A dashboard shows saved views. Make one first with “New view” in the menu."}</p>
      {/if}
      <div class="grid">
        {#each board.widgets as widget, at (keys[at])}
          {const label = $derived(`${widget.view}, ${kinds.find(([value]) => value === widget.kind)?.[1]}`)}
          <section class={{ full: widget.kind === "view" }} aria-label={label}>
            <header>
              <h2 title={label}>{widget.view}</h2>
              <button class="round" aria-label="Move {label} earlier" title="Move earlier" disabled={at === 0} onclick={(event) => swap(at, -1, event.currentTarget)}>{@html icons.chevronUp}</button>
              <button class="round" aria-label="Move {label} later" title="Move later" disabled={at === board.widgets.length - 1} onclick={(event) => swap(at, 1, event.currentTarget)}>{@html icons.chevronDown}</button>
              <button class="round" aria-label="Remove {label}" title="Remove widget" onclick={() => change((widgets) => widgets.filter((_, i) => i !== at))}>{@html icons.dismiss}</button>
            </header>
            <View {engine} {store} name={widget.view} {typesVersion} widget={widget.kind} {onopen} {onset} />
          </section>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .dashboard { display: flex; flex-direction: column; position: absolute; inset: 0; padding: var(--md) var(--lg) 0; }
  h1 { flex: none; margin: 0 0 var(--sm); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font: 700 36px/1.2 var(--font-ui); letter-spacing: -0.02em; }
  .tools, .bar, header { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); }
  .tools { flex: none; padding-bottom: var(--sm); }
  .tools label { display: flex; align-items: center; gap: var(--sm); color: var(--muted); }
  .tools select { width: auto; max-width: 100%; color: var(--text); }
  .space { flex: 1; }
  .quiet { background: transparent; color: var(--muted); }
  .bar { flex: none; padding: var(--sm) 0; }
  .bar :global(svg) { width: 16px; height: 16px; fill: var(--error); }
  .note { margin: var(--md) 0; color: var(--muted); }
  .scroll { flex: 1; min-height: 0; overflow: auto; padding-bottom: var(--lg); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(280px, 100%), 1fr)); gap: var(--md); }
  section { min-width: 0; padding: var(--sm) var(--md) var(--md); border: 1px solid var(--border); border-radius: 12px; }
  .full { grid-column: 1 / -1; }
  header { flex-wrap: nowrap; gap: var(--xs); margin-bottom: var(--sm); }
  h2 { flex: 1; min-width: 0; margin: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font: 600 16px var(--font-ui); }
  .round { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; color: var(--muted); }
  .round :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  @media (pointer: coarse) {
    .tools select, .tools button { min-height: 44px; }
    .round { width: 44px; height: 44px; }
  }
</style>
