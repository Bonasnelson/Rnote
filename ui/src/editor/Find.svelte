<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import type { TransactionSpec } from "@codemirror/state";
  import { icons } from "../theme/icons";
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
<div class="find" role="search" aria-label="Find in note" {onkeydown}>
  <div class="row">
    <input
      bind:this={field}
      aria-label="Find"
      placeholder="Find"
      spellcheck="false"
      value={query.text}
      oninput={(event) => ask({ ...query, text: event.currentTarget.value })}
    />
    <span class="count" role="status">
      {#if query.text}
        {count.of === 0 ? "No results" : count.at < 0 ? `${count.of} found` : `${count.at + 1} of ${count.of}`}
      {/if}
    </span>
    <button class="icon" aria-label="Previous match" title="Previous match (Shift+Enter)" disabled={!count.of} onclick={() => move(-1)}>{@html icons.chevronUp}</button>
    <button class="icon" aria-label="Next match" title="Next match (Enter)" disabled={!count.of} onclick={() => move(1)}>{@html icons.chevronDown}</button>
    <button class="action" aria-pressed={query.caseSensitive} onclick={() => ask({ ...query, caseSensitive: !query.caseSensitive })}>Match case</button>
    <button class="icon" aria-label="Close find" title="Close (Esc)" onclick={onclose}>{@html icons.dismiss}</button>
  </div>
  {#if replacing}
    <div class="row">
      <input aria-label="Replace with" placeholder="Replace with" spellcheck="false" bind:value={replacement} />
      <button class="action" disabled={!count.of} onclick={() => apply(replaceOne(view.state, replacement))}>Replace</button>
      <button class="action" disabled={!count.of} onclick={() => apply(replaceAll(view.state, replacement))}>Replace all</button>
    </div>
  {/if}
</div>

<style>
  .find { display: flex; flex-direction: column; gap: var(--xs); flex: none; padding: var(--xs) var(--sm); border-bottom: 1px solid var(--border); background: var(--panel); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--xs); }
  input { flex: 1; min-width: 160px; width: auto; max-width: 320px; }
  .count { min-width: 80px; color: var(--muted); }
  .icon { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-color: transparent; background: transparent; }
  .icon:hover:enabled { background: var(--surface); }
  .icon:disabled { border-color: transparent; }
  .icon :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  [aria-pressed="true"] { border-color: var(--accent); background: var(--wash); color: var(--accent); }
</style>
