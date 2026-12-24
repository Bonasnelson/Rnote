<script lang="ts" module>
  /** One step or two; it holds from note to note, and the lists beside the graph follow it. */
  export const steps = $state({ two: false });

  let drawn = 0;
  /** One drawing fades while the next one comes, each with a gradient of its own. */
  const nextId = () => `threads-${++drawn}`;
</script>

<script lang="ts">
  import type { Graph } from "../../../contract/types/Graph";
  import type { GraphNode } from "../../../contract/types/GraphNode";
  import { fade } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { expoOut } from "svelte/easing";
  import { base, fast, pop, slow, time } from "../theme/motion";
  import { draw, joined, label, move, type Placed } from "./graph";

  let { graph, idOf, onnode, onwhole }: {
    graph: Graph;
    /** Who a note is, also after a rename. */
    idOf: (path: string) => number;
    onnode: (node: GraphNode) => void;
    onwhole: () => void;
  } = $props();

  const drawing = $derived(draw(graph, steps.two));
  const further = $derived(graph.nodes.some((node) => node.step === 2));

  // One Tab stop: the dot last focused, or the current note.
  let focused = $state<string>();
  const stop = $derived(drawing?.nodes.find((node) => node.path === focused) ?? drawing?.nodes[0]);
  let dots = $state<Record<string, HTMLButtonElement>>({});

  /** The note under the pointer, or else the one with the focus: its links light up. */
  let over = $state<string>();
  let held = $state<string>();
  const lit = $derived.by(() => {
    const path = [over, held].find((at) => at !== undefined && drawing?.nodes.some((node) => node.path === at));
    return path === undefined ? undefined : { path, near: joined(drawing!, path) };
  });

  const down = (node: Placed) => node.row * 32 + 22;
  /** A curve to a neighbour, level at first to pass under the current note's name; from there one stem goes down past each note that hangs from it. */
  const thread = (from: Placed, to: Placed) =>
    to.step === 1
      ? `M${from.x},${down(from)} C${to.x},${down(from)} ${(from.x + to.x) / 2},${down(to)} ${to.x},${down(to)}`
      : `M${from.x},${down(from)} Q${to.x},${down(from)} ${to.x},${down(from) + 24} V${down(to)}`;
  const threads = $derived((drawing?.lines ?? []).map(([from, to]) => ({ from, to, d: thread(from, to) })));
  /** Each dot comes out of the note it is linked from. */
  const origin = $derived(new Map(drawing?.lines.map(([from, to]) => [to.path, from])));

  function onkeydown(event: KeyboardEvent, node: Placed) {
    if (!event.key.startsWith("Arrow")) return;
    event.preventDefault();
    dots[move(drawing!.nodes, node, event.key).path]?.focus();
  }
</script>

<h2>Graph</h2>
<div class="tools">
  <button onclick={onwhole}>Whole graph</button>
  {#if drawing && further}
    <button onclick={() => (steps.two = !steps.two)}>Show {steps.two ? "1 step" : "2 steps"}</button>
  {/if}
</div>
{#if drawing}
  {const centre = $derived(drawing.nodes[0]!)}
  {const height = $derived(drawing.rows * 32)}
  <div class="graph" role="group" aria-label="Graph of linked notes" style:height="{height}px">
    <!-- Other lines are a new drawing, which spreads from the current note; the same lines stay still. -->
    {#key threads.map(({ d }) => d).join()}
      {const id = nextId()}
      <svg
        width="280"
        {height}
        aria-hidden="true"
        style:--at="140px {down(centre)}px"
        style:--reach="{Math.hypot(140, Math.max(down(centre), height - down(centre)))}px"
        out:fade={{ duration: time(fast) }}
      >
        <defs>
          <radialGradient {id} gradientUnits="userSpaceOnUse" cx="140" cy={down(centre)} r="100">
            <stop /><stop offset="1" class="far" />
          </radialGradient>
        </defs>
        {#each threads as { from, to, d } (d)}
          {const on = $derived(lit && (from.path === lit.path || to.path === lit.path))}
          <path {d} stroke="url(#{id})" class={{ on, off: lit && !on }} />
        {/each}
      </svg>
    {/key}
    {#each drawing.nodes as node, i (idOf(node.path))}
      {const from = $derived(origin.get(node.path) ?? node)}
      <button
        bind:this={dots[node.path]}
        class={{ current: node.step === 0, missing: node.missing, outer: node.step === 2, right: node.x > 140, off: lit && !lit.near.has(node.path) }}
        style:left="{node.x}px"
        style:top="{down(node)}px"
        style:--from="{from.x - node.x}px, {down(from) - down(node)}px"
        style:--wait="{i * 16}ms"
        tabindex={node.path === stop?.path ? 0 : -1}
        title={node.missing ? `${node.name} (missing)` : node.name}
        aria-label={node.step === 0 ? `${node.name}, this note` : node.missing ? `${node.name} (missing)` : node.name}
        animate:flip={{ duration: time(slow), easing: expoOut }}
        out:pop
        onpointerenter={() => (over = node.path)}
        onpointerleave={() => (over = undefined)}
        onfocus={() => (focused = held = node.path)}
        onblur={() => (held = undefined)}
        onkeydown={(event) => onkeydown(event, node)}
        onclick={() => onnode(node)}
      >
        <span>{label(node)}</span>
      </button>
    {/each}
  </div>
  {#if drawing.more}
    <p in:fade={{ duration: time(base) }}>{drawing.more} more not drawn</p>
  {/if}
{:else}
  <p>Linked notes are drawn here. Type [[ to link this note to another.</p>
{/if}

<style>
  h2 { margin-bottom: var(--md); }
  /* Beside the heading, so it stays under the pointer as the graph grows. */
  .tools { position: absolute; top: 12px; right: 12px; display: flex; gap: var(--xs); }
  .tools button { border-radius: var(--radius-pill); font-weight: 600; }
  /* The full width of the margin, past its padding. */
  .graph { position: relative; width: 280px; margin: 0 calc(-1 * var(--md)) var(--sm); }
  svg { position: absolute; inset: 0; animation: spread calc(2 * var(--slow)) var(--out) backwards; }
  path { fill: none; stroke-width: 1.5px; transition: opacity var(--base) ease-out; }
  path.on { stroke: var(--accent); stroke-width: 2px; }
  path.off { opacity: 0.3; }
  stop { stop-color: var(--accent); }
  .far { stop-color: var(--edge); }
  .graph button { position: absolute; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; border-radius: 50%; background: transparent; translate: -50% -50%; animation: settle var(--slow) var(--spring) var(--wait) backwards; }
  /* The dot. Its size, place and dashes tell the kinds apart, not only its colour. */
  .graph button::after { content: ""; position: absolute; top: 50%; left: 50%; width: 8px; height: 8px; border-radius: 50%; background: var(--muted); translate: -50% -50%; transition: scale var(--base) var(--spring), opacity var(--base) ease-out; }
  .graph button.current::after { width: 12px; height: 12px; background: var(--accent); }
  .graph button.outer::after { width: 6px; height: 6px; }
  .graph button.missing::after { width: 11px; height: 11px; border: 1.5px dashed var(--muted); background: var(--glass); }
  .graph button:hover::after, .graph button:focus-visible::after { scale: 1.4; }
  /* Only the dots step back: every name stays easy to read. */
  .graph button.off::after { opacity: 0.4; }
  span { position: absolute; bottom: calc(100% - var(--xs)); left: 50%; max-width: 128px; overflow: hidden; background: var(--glass); border-radius: 4px; color: var(--text); font-size: 12px; line-height: 16px; white-space: nowrap; text-overflow: ellipsis; transform: translateX(-50%); }
  .current span { color: var(--accent); font-weight: 600; }
  /* A second-step note has its row to itself, so its name is beside it. */
  .outer span { bottom: var(--xs); left: calc(100% - var(--xs)); max-width: 112px; transform: none; }
  .outer.right span { right: calc(100% - var(--xs)); left: auto; }
  p { margin: var(--xs) 0 0; color: var(--muted); }
  @keyframes settle { from { opacity: 0; transform: translate(var(--from)) scale(0.3); } }
  @keyframes spread { from { clip-path: circle(0 at var(--at)); } to { clip-path: circle(var(--reach) at var(--at)); } }
</style>
