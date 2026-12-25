<!-- Records as bars in time, from one date property to another. -->
<script lang="ts">
  import type { Record as Row } from "../../../contract/types/Record";
  import { title } from "../files/tree";
  import { draggable } from "./drag";
  import { addMonths, dayNumber, dayText, today } from "./logic";
  import Undated from "./Undated.svelte";

  let { rows, property, end, onopen, onwrite }: {
    rows: Row[];
    property: string;
    /** The property a bar ends at, if the view has one. */
    end: string | null;
    onopen: (path: string) => void;
    onwrite: (path: string, property: string, value: string | null) => void;
  } = $props();

  const day = (row: Row, name: string | null) => dayNumber(row.values.find((one) => one.name === name)?.value);
  const bars = $derived(
    rows.flatMap((row) => {
      const from = day(row, property);
      if (from === null) return [];
      const to = day(row, end);
      return [{ row, from, to: to === null || to < from ? from : to, ends: to !== null }];
    }),
  );
  const first = $derived(Math.min(...bars.map((bar) => bar.from)) - 3);
  const last = $derived(Math.max(...bars.map((bar) => bar.to)) + 7);
  /** Pixels to a day: fewer the longer the time shown. */
  const wide = $derived(last - first <= 90 ? 24 : last - first <= 730 ? 6 : 2);
  /** Marks along the top: each Monday while days are wide, else each month. */
  const marks = $derived.by(() => {
    const found: { at: number; label: string }[] = [];
    if (!bars.length) return found;
    const add = (at: number, shape: Intl.DateTimeFormatOptions) =>
      found.push({ at, label: new Date(`${dayText(at)}T00:00:00`).toLocaleDateString(undefined, shape) });
    if (wide === 24) {
      for (let at = first; at <= last; at++)
        if (new Date(`${dayText(at)}T00:00:00`).getDay() === 1) add(at, { day: "numeric", month: "short" });
    } else {
      for (let month = addMonths(dayText(first).slice(0, 7), 1); dayNumber(`${month}-01`)! <= last; month = addMonths(month, 1))
        add(dayNumber(`${month}-01`)!, { month: "short", year: "2-digit" });
    }
    return found;
  });

  /** Both ends move together, so the bar keeps its length. */
  function move(bar: (typeof bars)[number], by: number) {
    if (!by) return;
    onwrite(bar.row.path, property, dayText(bar.from + by));
    if (bar.ends && end && end !== property) onwrite(bar.row.path, end, dayText(bar.to + by));
  }
  function key(event: KeyboardEvent, bar: (typeof bars)[number]) {
    const by = !event.altKey ? 0 : event.key === "ArrowLeft" ? -1 : event.key === "ArrowRight" ? 1 : 0;
    if (!by) return;
    event.preventDefault();
    move(bar, by);
  }
  const span = (bar: (typeof bars)[number]) => (bar.from === bar.to ? dayText(bar.from) : `${dayText(bar.from)} to ${dayText(bar.to)}`);
</script>

{#if bars.length}
  <p>Drag a bar to move it, or press Alt and the left or right arrow key on it.</p>
  <div class="chart">
    <div class="line head">
      <span class="name"></span>
      <span class="track" style:width="{(last - first + 1) * wide}px">
        {#each marks as mark (mark.at)}<span class="mark" style:left="{(mark.at - first) * wide}px">{mark.label}</span>{/each}
      </span>
    </div>
    {#each bars as bar (bar.row.path)}
      <div class="line">
        <button class="name" title={bar.row.path} onclick={() => onopen(bar.row.path)}>{title(bar.row.path)}</button>
        <span class="track" style:width="{(last - first + 1) * wide}px">
          <span class="now" style:left="{(dayNumber(today())! - first) * wide}px" hidden={dayNumber(today())! < first || dayNumber(today())! > last}></span>
          <button
            class="bar"
            style:left="{(bar.from - first) * wide}px"
            style:width="{Math.max((bar.to - bar.from + 1) * wide, 12)}px"
            title={span(bar)}
            aria-label="{title(bar.row.path)}, {span(bar)}"
            onclick={() => onopen(bar.row.path)}
            onkeydown={(event) => key(event, bar)}
            {@attach draggable((dx) => move(bar, Math.round(dx / wide)))}
          ></button>
        </span>
      </div>
    {/each}
  </div>
{/if}

<Undated rows={rows.filter((row) => day(row, property) === null)} {property} {onopen} {onwrite} />

<style>
  p { margin: 0 0 var(--sm); color: var(--muted); font-size: 12px; }
  .chart { overflow-x: auto; border: 1px solid var(--border); border-radius: 12px; }
  .line { display: flex; width: max-content; min-width: 100%; border-bottom: 1px solid var(--border); }
  .line:last-child { border-bottom: 0; }
  .name { position: sticky; left: 0; z-index: 1; flex: 0 0 160px; overflow: hidden; border-radius: 0; background: var(--surface); white-space: nowrap; text-overflow: ellipsis; text-align: left; }
  .track { position: relative; flex: none; min-height: 36px; }
  .head .track { min-height: 24px; }
  .mark { position: absolute; top: 0; bottom: 0; padding-left: var(--xs); border-left: 1px solid var(--border); color: var(--muted); white-space: nowrap; font-size: 12px; line-height: 24px; }
  .now { position: absolute; top: 0; bottom: 0; width: 1px; background: var(--accent); }
  .bar { position: absolute; top: 8px; height: 20px; min-height: 0; padding: 0; border-radius: 6px; background: var(--fill); touch-action: none; cursor: grab; }
  @media (pointer: coarse) {
    .name { min-height: 44px; }
    .track { min-height: 44px; }
    .bar { top: 0; height: 44px; }
  }
</style>
