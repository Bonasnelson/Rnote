<script lang="ts" module>
  /** One step or two; it holds from note to note. */
  let two = $state(false);
</script>

<script lang="ts">
  import type { Graph } from "../../../contract/types/Graph";
  import { draw, label, move, type Placed } from "./graph";

  let { graph, onnode }: { graph: Graph; onnode: (node: Placed) => void } = $props();

  const drawing = $derived(draw(graph, two));
  const further = $derived(graph.nodes.some((node) => node.step === 2));

  // One Tab stop: the dot last focused, or the current note.
  let focused = $state<string>();
  const stop = $derived(drawing?.nodes.find((node) => node.path === focused) ?? drawing?.nodes[0]);
  let dots = $state<Record<string, HTMLButtonElement>>({});

  const across = (node: Placed) => `${(node.x / 280) * 100}%`;
  const down = (node: Placed) => node.row * 32 + 22;

  function onkeydown(event: KeyboardEvent, node: Placed) {
    if (!event.key.startsWith("Arrow")) return;
    event.preventDefault();
    dots[move(drawing!.nodes, node, event.key).path]?.focus();
  }
</script>

{#if drawing}
  <div class="local">
    <div class="graph" role="group" aria-label="Graph of linked notes" style:height="{drawing.rows * 32}px">
      <svg viewBox="0 0 280 {drawing.rows * 32}" preserveAspectRatio="none" aria-hidden="true">
        {#each drawing.lines as [from, to] (to.path)}
          <line x1={from.x} y1={down(from)} x2={to.x} y2={down(to)} />
        {/each}
      </svg>
      {#each drawing.nodes as node (node.path)}
        <button
          bind:this={dots[node.path]}
          class={{ current: node.step === 0, missing: node.missing, outer: node.step === 2, right: node.x > 140 }}
          style:left={across(node)}
          style:top="{down(node)}px"
          tabindex={node.path === stop?.path ? 0 : -1}
          title={node.missing ? `${node.name} (missing)` : node.name}
          aria-label={node.step === 0 ? `${node.name}, this note` : node.missing ? `${node.name} (missing)` : node.name}
          onfocus={() => (focused = node.path)}
          onkeydown={(event) => onkeydown(event, node)}
          onclick={() => onnode(node)}
        >
          <span>{label(node)}</span>
        </button>
      {/each}
    </div>
    {#if further}
      <button class="action" onclick={() => (two = !two)}>Show {two ? "1 step" : "2 steps"}</button>
    {/if}
    {#if drawing.more}
      <p>{drawing.more} more not drawn</p>
    {/if}
  </div>
{/if}

<style>
  .local { margin-bottom: var(--lg); }
  /* The full width of the margin, past its padding. */
  .graph { position: relative; margin: 0 calc(-1 * var(--md)) var(--sm); }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; }
  line { stroke: var(--edge); stroke-width: 1px; vector-effect: non-scaling-stroke; }
  .graph button { position: absolute; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; border-radius: 50%; background: transparent; transform: translate(-50%, -50%); }
  /* The dot. Its size, place and dashes tell the kinds apart, not only its colour. */
  .graph button::after { content: ""; position: absolute; top: 50%; left: 50%; width: 8px; height: 8px; border-radius: 50%; background: var(--muted); transform: translate(-50%, -50%); }
  .graph button.current::after { width: 12px; height: 12px; background: var(--accent); }
  .graph button.outer::after { width: 6px; height: 6px; }
  .graph button.missing::after { width: 11px; height: 11px; border: 1.5px dashed var(--muted); background: var(--surface); }
  span { position: absolute; bottom: calc(100% - var(--xs)); left: 50%; max-width: 128px; overflow: hidden; background: var(--surface); color: var(--text); font-size: 12px; line-height: 16px; white-space: nowrap; text-overflow: ellipsis; transform: translateX(-50%); }
  .current span { color: var(--accent); font-weight: 600; }
  /* A second-step note is named on hover or focus, and kept inside the margin. */
  .outer span { display: none; z-index: 1; left: 0; transform: none; }
  .outer.right span { left: auto; right: 0; }
  .outer:hover, .outer:focus-visible { z-index: 1; }
  .outer:hover span, .outer:focus-visible span { display: block; }
  p { margin: var(--xs) 0 0; color: var(--muted); }
</style>
