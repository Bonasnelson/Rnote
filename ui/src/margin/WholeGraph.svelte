<script lang="ts">
  import type { Counted } from "../../../contract/types/Counted";
  import type { Graph } from "../../../contract/types/Graph";
  import type { GraphNode } from "../../../contract/types/GraphNode";
  import { onMount } from "svelte";
  import Floating from "../theme/Floating.svelte";
  import { label } from "./graph";
  import { spread, toward, type Dot } from "./whole";

  let { load, current, onnode, onclose }: {
    load: () => Promise<Counted<Graph>>;
    /** The open note: it is marked and takes the focus. */
    current?: string;
    onnode: (node: GraphNode) => void;
    onclose: () => void;
  } = $props();

  let answer = $state.raw<Counted<Graph>>();
  onMount(() => {
    load().then(
      (found) => (answer = found),
      (error) => (answer = { state: "failed", reason: String(error?.message ?? error) }),
    );
  });

  const drawing = $derived(answer?.state === "ready" ? spread(answer.value) : undefined);
  // The open note first, so the dialog's focus lands on it.
  const dots = $derived([...(drawing?.nodes ?? [])].sort((a, b) => Number(b.path === current) - Number(a.path === current)));

  let buttons = $state<Record<string, HTMLButtonElement>>({});
  let focused = $state<string>();
  let over = $state<string>();
  const stop = $derived(focused ?? dots[0]?.path);
  const lit = $derived(over ?? focused);
  const near = $derived(new Set(drawing?.lines.filter((ends) => ends.some((end) => end.path === lit)).flatMap((ends) => ends.map((end) => end.path))));

  function first(button: HTMLButtonElement) {
    button.focus();
    button.scrollIntoView({ block: "center", inline: "center" });
  }

  function onkeydown(event: KeyboardEvent, node: Dot) {
    if (!event.key.startsWith("Arrow")) return;
    event.preventDefault();
    buttons[toward(dots, node, event.key).path]?.focus();
  }
</script>

<Floating heading="Whole graph" large {onclose}>
  {#snippet children(close)}
    <button class="action close" onclick={close}>Close</button>
    {#if !answer || answer.state === "counting"}
      <p role="status">{answer ? "Links are still being counted. Open the graph again in a moment." : "Counting links…"}</p>
    {:else if answer.state === "failed"}
      <p role="alert">The graph could not be read. {answer.reason}</p>
    {:else if !dots.length}
      <p>No notes yet. Every note in the folder is drawn here, with its links.</p>
    {:else}
      {#if drawing!.more}<p>The {dots.length} most linked notes. {drawing!.more} more not drawn.</p>{/if}
      <div class="scroll">
        <div class="graph" role="group" aria-label="Graph of all notes" style:width="{drawing!.width}px" style:height="{drawing!.height}px">
          <svg width={drawing!.width} height={drawing!.height} aria-hidden="true">
            {#each drawing!.lines as [from, to] (from.path + "\n" + to.path)}
              {const on = $derived(from.path === lit || to.path === lit)}
              <line x1={from.x} y1={from.y} x2={to.x} y2={to.y} class={{ on, off: lit && !on }} />
            {/each}
          </svg>
          {#each dots as node, i (node.path)}
            <button
              bind:this={buttons[node.path]}
              {@attach i === 0 && first}
              class={{ dot: true, current: node.path === current, missing: node.missing, off: lit && node.path !== lit && !near.has(node.path) }}
              style:left="{node.x}px"
              style:top="{node.y}px"
              tabindex={node.path === stop ? 0 : -1}
              title={node.missing ? `${node.name} (missing)` : node.name}
              aria-label={node.path === current ? `${node.name}, this note` : node.missing ? `${node.name} (missing)` : node.name}
              onpointerenter={() => (over = node.path)}
              onpointerleave={() => (over = undefined)}
              onfocus={() => (focused = node.path)}
              onkeydown={(event) => onkeydown(event, node)}
              onclick={() => {
                close();
                onnode(node);
              }}
            >
              <span>{label(node)}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  {/snippet}
</Floating>

<style>
  .close { position: absolute; top: var(--md); right: var(--md); }
  p { margin: var(--md) 0 0; color: var(--muted); }
  .scroll { display: flex; flex: 1; min-height: 0; margin-top: var(--md); overflow: auto; }
  /* Auto margins centre a small graph and still let a large one scroll to every side. */
  .graph { position: relative; flex: none; margin: auto; }
  svg { position: absolute; inset: 0; }
  line { stroke: var(--edge); stroke-width: 1.5px; transition: opacity var(--base) ease-out; }
  line.on { stroke: var(--accent); stroke-width: 2px; }
  line.off { opacity: 0.3; }
  .dot { position: absolute; width: 24px; height: 24px; min-height: 0; padding: 0; border: 0; border-radius: 50%; background: transparent; translate: -50% -50%; }
  .dot::after { content: ""; position: absolute; top: 50%; left: 50%; width: 8px; height: 8px; border-radius: 50%; background: var(--muted); translate: -50% -50%; transition: scale var(--base) var(--spring), opacity var(--base) ease-out; }
  .current::after { width: 12px; height: 12px; background: var(--accent); }
  .missing::after { width: 11px; height: 11px; border: 1.5px dashed var(--muted); background: var(--surface); }
  .dot:hover::after, .dot:focus-visible::after { scale: 1.4; }
  .dot.off::after { opacity: 0.4; }
  span { position: absolute; top: calc(100% - var(--xs)); left: 50%; max-width: 128px; overflow: hidden; color: var(--text); font-size: 12px; line-height: 16px; white-space: nowrap; text-overflow: ellipsis; transform: translateX(-50%); }
  .current span { color: var(--accent); font-weight: 600; }
</style>
