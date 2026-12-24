<script lang="ts" module>
  import type { Backlink } from "../../../contract/types/Backlink";
  import type { Graph } from "../../../contract/types/Graph";
  import type { GraphNode } from "../../../contract/types/GraphNode";
  import type { Resolved } from "../../../contract/types/Resolved";

  /** What is known about the links of the note at `path`. */
  export type NoteLinks = { path: string } & ({ failed: string } | { here: Backlink[]; out: Resolved[]; graph: Graph });
</script>

<script lang="ts">
  import { title } from "../files/tree";
  import { notChecked } from "./count";
  import LocalGraph, { steps } from "./Graph.svelte";

  // No `links` while they are read. A `draft` has no file, so nothing is saved to read.
  let { links, draft, skipped, idOf, onopen, onfollow, onnode, onwhole }: {
    links?: NoteLinks;
    draft: boolean;
    skipped: number;
    /** Who a note is, also after a rename. */
    idOf: (path: string) => number;
    onopen: (path: string, line: number) => void;
    onfollow: (target: string) => void;
    onnode: (node: GraphNode) => void;
    onwhole: () => void;
  } = $props();

  const folderOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));

  /** The notes two steps away, each with the neighbour it is reached by. */
  const further = $derived.by(() => {
    if (!steps.two || !links || "failed" in links) return [];
    const { nodes, edges } = links.graph;
    const near = nodes.filter((node) => node.step === 1);
    return nodes
      .filter((node) => node.step === 2)
      .map((node) => ({
        node,
        by: near.find(({ path }) => edges.some(({ from, to }) => (from === path && to === node.path) || (to === path && from === node.path))),
      }));
  });

  function onkeydown(event: KeyboardEvent) {
    const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!by) return;
    const rows = [...(event.currentTarget as HTMLElement).querySelectorAll("button")];
    const next = rows[rows.indexOf(document.activeElement as HTMLButtonElement) + by];
    if (!next) return;
    event.preventDefault();
    next.focus();
  }
</script>

<!-- The graph has its own arrow keys, so it stays outside the rows. -->
{#if !draft && links && !("failed" in links)}
  <div class="glass"><LocalGraph graph={links.graph} {idOf} {onnode} {onwhole} /></div>
{/if}
<!-- The arrows move between the rows, which are buttons already. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="glass rows" {onkeydown}>
  {#if draft}
    <p>Links show once the note is saved.</p>
  {:else if links && "failed" in links}
    <p role="alert">Can't count links. {links.failed}</p>
  {:else if links}
    <h2>Links here</h2>
    {#each links.here as { path, at }, i}
      <button style:--turn={i} onclick={() => onopen(path, at.line)}>
        <span class="name">{title(path)}</span>
        <span class="quote">{at.text.slice(0, at.start)}<span class="match">{at.text.slice(at.start, at.end)}</span>{at.text.slice(at.end)}</span>
      </button>
    {:else}
      <p>No notes link here yet. Type [[ in another note to link to this one.</p>
    {/each}
    <h2>Links from this note</h2>
    {#each links.out as to, i (to.target)}
      <button style:--turn={links.here.length + i} onclick={() => onfollow(to.target)}>
        <span class={["name", { missing: to.status === "missing" }]}>{to.status === "attachment" ? to.path : title(to.path)}</span>
        {#if to.status === "missing"}
          <span class="quote">No note yet</span>
        {:else if folderOf(to.path)}
          <span class="quote">{folderOf(to.path)}</span>
        {/if}
      </button>
    {:else}
      <p>No links yet. Type [[ to connect this note.</p>
    {/each}
    {#if further.length}
      <h2>Two steps away</h2>
      {#each further as { node, by }, i (node.path)}
        <button style:--turn={i} onclick={() => onnode(node)}>
          <span class={["name", { missing: node.missing }]}>{node.name}</span>
          <span class="quote">{node.missing ? "No note yet, linked from" : "By way of"} {by?.name}</span>
        </button>
      {/each}
    {/if}
    {#if skipped}
      <p>{notChecked(skipped)}</p>
    {/if}
  {/if}
</div>

<style>
  /* In a low window the graph gives way too, and scrolls. */
  .glass { position: relative; flex: 0 1 auto; min-height: 128px; padding: var(--md); overflow: hidden auto; }
  .rows { flex-shrink: 1000; }
  h2 { margin: var(--lg) 0 var(--xs); }
  h2:first-child { margin-top: 0; }
  p { margin: 0 0 var(--sm); color: var(--muted); }
  /* The words line up with the headings; the ground shows past them. */
  button { display: flex; flex-direction: column; justify-content: center; width: calc(100% + 2 * var(--sm)); min-height: 36px; margin: 0 calc(-1 * var(--sm)); padding: var(--xs) var(--sm); border: 0; background: transparent; text-align: left; animation: arrive var(--slow) var(--out) calc(min(var(--turn), 8) * 24ms) backwards; }
  button:hover { background: var(--panel); }
  button:focus-visible { outline-offset: -2px; }
  span { max-width: 100%; overflow-wrap: anywhere; }
  .missing { text-decoration: underline dashed; }
  .quote { color: var(--muted); font-size: 12px; }
  .match { color: var(--accent); }
  @keyframes arrive { from { opacity: 0; transform: translateY(8px); } }
</style>
