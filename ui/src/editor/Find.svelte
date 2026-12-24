<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import type { TransactionSpec } from "@codemirror/state";
  import { icons } from "../theme/icons";
  import { pop } from "../theme/motion";
  import { at, found, replaceAll, replaceOne, step, type Query } from "./find";

  let { view, seen, query, replacing, onquery, onclose }: {
    view: EditorView;
    /** Changes when the note's text, its selection or the query do. */
    seen: number;
    query: Query;
    replacing: boolean;
    onquery: (query: Query) => void;
    onclose: () => void;
  } = $props();

  let field: HTMLInputElement;
  let replacement = $state("");
  const count = $derived.by(() => {
    void seen;
    return { at: at(view.state), of: found(view.state).length };
  });

  export function focus() {
    field.focus();
    field.select();
  }

  const apply = (spec: TransactionSpec | undefined) => spec && view.dispatch(spec);
  const move = (by: 1 | -1) => apply(step(view.state, by));

  function ask(next: Query) {
    onquery(next);
    apply(step(view.state, 1, true));
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "Escape") {
      event.preventDefault();
      return onclose();
    }
    if (event.key !== "Enter" || !(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    if (event.target === field) move(event.shiftKey ? -1 : 1);
    else apply(replaceOne(view.state, replacement));
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys of the fields inside) -->
<div class="find" role="search" aria-label="Find in note" transition:pop={{ from: 0.92 }} {onkeydown}>
  <div class="row">
    <input
      bind:this={field}
      aria-label="Find"
      placeholder="Find"
      spellcheck="false"
      value={query.text}
      oninput={(event) => ask({ ...query, text: event.currentTarget.value })}
    />
    <div class="tools">
      <span class="count" role="status">
        {#if query.text}
          {count.of === 0 ? "No results" : count.at < 0 ? `${count.of} found` : `${count.at + 1} of ${count.of}`}
        {/if}
      </span>
      <button class="icon" aria-label="Previous match" title="Previous match (Shift+Enter)" disabled={!count.of} onclick={() => move(-1)}>{@html icons.chevronUp}</button>
      <button class="icon" aria-label="Next match" title="Next match (Enter)" disabled={!count.of} onclick={() => move(1)}>{@html icons.chevronDown}</button>
      <button class="action" aria-pressed={query.caseSensitive} onclick={() => ask({ ...query, caseSensitive: !query.caseSensitive })}>Match case</button>
      <button class="icon close" aria-label="Close find" title="Close (Esc)" onclick={onclose}>{@html icons.dismiss}</button>
    </div>
  </div>
  {#if replacing}
    <div class="row" in:pop={{ from: 0.96 }}>
      <input aria-label="Replace with" placeholder="Replace with" spellcheck="false" bind:value={replacement} />
      <div class="tools">
        <button class="action" disabled={!count.of} onclick={() => apply(replaceOne(view.state, replacement))}>Replace</button>
        <button class="action" disabled={!count.of} onclick={() => apply(replaceAll(view.state, replacement))}>Replace all</button>
      </div>
    </div>
  {/if}
</div>

<style>
  /* Both rows share their columns. */
  .find { position: relative; z-index: 2; display: grid; flex: none; grid-template-columns: minmax(0, 320px) minmax(max-content, 1fr); gap: var(--sm); margin: var(--md) var(--lg) 0; padding: var(--sm); border-radius: var(--radius-lg); background: var(--panel); transform-origin: 100% 0; }
  /* Leaving, it takes no room, so that the text glides back at once. */
  :global(.editor:not(.finding)) .find { position: absolute; inset: 0 0 auto; }
  .row { display: grid; grid-column: 1 / -1; grid-template-columns: subgrid; align-items: center; }
  .tools { display: flex; align-items: center; gap: var(--xs); }
  .action { background: var(--border); }
  .action:hover:enabled { background: var(--surface); }
  input { border-radius: var(--radius-pill); background: var(--surface); }
  .count { flex: none; min-width: 72px; padding: 0 var(--xs); color: var(--muted); font-variant-numeric: tabular-nums; }
  .icon { display: grid; flex: none; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; }
  .icon:hover:enabled { background: var(--border); }
  .icon :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .close { margin-left: auto; }
  .action[aria-pressed="true"], .action[aria-pressed="true"]:hover { box-shadow: inset 0 0 0 1px var(--accent); background: var(--wash); color: var(--accent); }
  @container (max-width: 560px) {
    .find { grid-template-columns: minmax(0, 1fr); margin: var(--sm) var(--sm) 0; }
    .row { gap: var(--xs); }
  }
</style>
