<script lang="ts" module>
  import type { Backlink } from "../../../contract/types/Backlink";
  import type { Graph } from "../../../contract/types/Graph";
  import type { Resolved } from "../../../contract/types/Resolved";

  /** What is known about the links of the note at `path`. */
  export type NoteLinks = { path: string } & ({ failed: string } | { here: Backlink[]; out: Resolved[]; graph: Graph });
</script>

<script lang="ts">
  import { title } from "../files/tree";
  import { notChecked } from "./count";
  import LocalGraph from "./Graph.svelte";
  import type { Placed } from "./graph";

  // No `links` while they are read. A `draft` has no file, so nothing is saved to read.
  let { links, draft, skipped, onopen, onfollow, onnode }: {
    links?: NoteLinks;
    draft: boolean;
    skipped: number;
    onopen: (path: string, line: number) => void;
    onfollow: (target: string) => void;
    onnode: (node: Placed) => void;
  } = $props();

  const folderOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));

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
  <LocalGraph graph={links.graph} {onnode} />
{/if}
<!-- The arrows move between the rows, which are buttons already. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div {onkeydown}>
  {#if draft}
    <p>Links show once the note is saved.</p>
  {:else if links && "failed" in links}
    <p role="alert">Can't count links. {links.failed}</p>
  {:else if links}
    <h2>Links here</h2>
    {#each links.here as { path, at }}
      <button onclick={() => onopen(path, at.line)}>
        <span class="name">{title(path)}</span>
        <span class="quote">{at.text.slice(0, at.start)}<span class="match">{at.text.slice(at.start, at.end)}</span>{at.text.slice(at.end)}</span>
      </button>
    {:else}
      <p>No notes link here yet. Type [[ in another note to link to this one.</p>
    {/each}
    <h2>Links from this note</h2>
    {#each links.out as to (to.target)}
      <button title={to.status === "missing" ? "No note yet" : undefined} onclick={() => onfollow(to.target)}>
        <span class={["name", { missing: to.status === "missing" }]}>{to.status === "attachment" ? to.path : title(to.path)}</span>
        {#if folderOf(to.path)}<span class="quote">{folderOf(to.path)}</span>{/if}
      </button>
    {:else}
      <p>No links yet. Type [[ to connect this note.</p>
    {/each}
    {#if skipped}
      <p>{notChecked(skipped)}</p>
    {/if}
  {/if}
</div>

<style>
  h2 { margin: var(--lg) 0 var(--xs); }
  h2:first-child { margin-top: 0; }
  p { margin: 0 0 var(--sm); color: var(--muted); }
  button { display: flex; flex-direction: column; width: 100%; min-height: 28px; padding: var(--xs) var(--sm); border-color: transparent; text-align: left; }
  button:focus-visible { outline-offset: -2px; }
  span { max-width: 100%; overflow-wrap: anywhere; }
  .missing { text-decoration: underline dashed; }
  .quote { color: var(--muted); font-size: 12px; }
  .match { color: var(--accent); }
</style>
