<!-- A pad for pen, finger or mouse. The drawing is kept when this closes, until it is in a note. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { fits, inPad, type Stroke } from "./logic";

  let { strokes, oninsert, onclose }: {
    /** Changed here; its owner keeps it between openings. */
    strokes: Stroke[];
    oninsert: (how: "picture" | "text") => Promise<void>;
    onclose: () => void;
  } = $props();

  let canvas: HTMLCanvasElement;
  let count = $state(0);
  let cleared = $state.raw<Stroke[]>([]);
  let busy = $state(false);
  let problem = $state("");
  let pen: number | undefined;

  function line(stroke: Stroke, from = 0) {
    const to = canvas.getContext("2d")!;
    to.beginPath();
    to.moveTo(...stroke[Math.max(0, from - 1)]!);
    // A single point is drawn as a dot.
    for (const point of stroke.slice(from)) to.lineTo(...point);
    to.stroke();
  }

  function redraw() {
    const ratio = devicePixelRatio;
    canvas.width = canvas.clientWidth * ratio;
    canvas.height = canvas.clientHeight * ratio;
    const to = canvas.getContext("2d")!;
    to.scale(ratio, ratio);
    to.lineWidth = 2.5;
    to.lineCap = to.lineJoin = "round";
    for (const stroke of strokes) line(stroke);
    count = strokes.length;
  }

  onMount(() => {
    const watch = new ResizeObserver(redraw);
    watch.observe(canvas);
    return () => watch.disconnect();
  });

  const point = (event: PointerEvent): [number, number] => {
    const box = canvas.getBoundingClientRect();
    // The dialog may still be growing: its size on screen is not yet its own.
    return [inPad(((event.clientX - box.left) * canvas.clientWidth) / box.width), inPad(((event.clientY - box.top) * canvas.clientHeight) / box.height)];
  };

  function down(event: PointerEvent) {
    if (event.button !== 0 || pen !== undefined || busy || !fits(strokes, true)) return;
    pen = event.pointerId;
    canvas.setPointerCapture(pen);
    problem = "";
    cleared = [];
    strokes.push([point(event)]);
    line(strokes.at(-1)!);
    count = strokes.length;
  }
  function move(event: PointerEvent) {
    if (event.pointerId !== pen) return;
    if (!fits(strokes, false)) return void (problem = "The drawing is full.");
    const stroke = strokes.at(-1)!;
    stroke.push(point(event));
    line(stroke, stroke.length - 1);
  }
  function up(event: PointerEvent) {
    if (event.pointerId === pen) pen = undefined;
  }

  function undo() {
    if (strokes.length) strokes.pop();
    else strokes.push(...cleared.splice(0));
    redraw();
  }
  function clear() {
    cleared = strokes.splice(0);
    redraw();
  }
  function onkeydown(event: KeyboardEvent) {
    if (!event.ctrlKey || event.key.toLowerCase() !== "z") return;
    event.preventDefault();
    event.stopPropagation();
    undo();
  }

  async function insert(how: "picture" | "text", close: () => void) {
    busy = true;
    problem = "";
    try {
      await oninsert(how);
      strokes.length = 0;
      close();
    } catch (error) {
      problem = reason(error);
    }
    busy = false;
  }
</script>

<Floating heading="Draw" large {onclose}>
  {#snippet children(close)}
    <!-- svelte-ignore a11y_no_static_element_interactions (only Ctrl+Z, for the pad below) -->
    <div class="body" {onkeydown}>
      <canvas bind:this={canvas} aria-label="Drawing pad" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up}></canvas>
      {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
      <div class="actions">
        <button class="action" disabled={busy || (!count && !cleared.length)} onclick={undo}>Undo</button>
        <button class="action" disabled={busy || !count} onclick={clear}>Clear</button>
        <span class="gap"></span>
        <button class="action" onclick={close}>Close</button>
        <button class="action" disabled={busy || !count} onclick={() => void insert("text", close)}>Insert as text</button>
        <button class="action primary" disabled={busy || !count} onclick={() => void insert("picture", close)}>Insert drawing</button>
      </div>
    </div>
  {/snippet}
</Floating>

<style>
  .body { display: flex; flex: 1; flex-direction: column; min-height: 0; }
  /* Black on white in both themes: the saved picture looks like this. */
  canvas { flex: 1; width: 100%; min-height: 0; border-radius: var(--radius); background: #fff; color-scheme: light; touch-action: none; cursor: crosshair; }
  .actions { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); padding-top: var(--md); }
  .gap { flex: 1; }
  @media (pointer: coarse) {
    button { min-height: 44px; }
  }
</style>
