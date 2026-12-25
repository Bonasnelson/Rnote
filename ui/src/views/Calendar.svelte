<!-- Records on the days of a month, placed by one date property. -->
<script lang="ts">
  import type { CalendarEvent } from "../../../contract/types/CalendarEvent";
  import type { Record as Row } from "../../../contract/types/Record";
  import { eventsBetween, timeOf } from "../calendar/logic";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { title } from "../files/tree";
  import { addDays } from "../plan/logic";
  import { icons } from "../theme/icons";
  import { draggable } from "./drag";
  import { addMonths, dayNumber, dayText, monthWeeks, today } from "./logic";
  import Undated from "./Undated.svelte";

  let { engine, rows, property, onopen, onwrite }: {
    engine: Engine;
    rows: Row[];
    property: string;
    onopen: (path: string) => void;
    onwrite: (path: string, property: string, value: string | null) => void;
  } = $props();

  let month = $state(today().slice(0, 7));
  // The linked calendar's events are shown beside the notes; they are not moved or opened from here.
  let events = $state.raw<CalendarEvent[]>([]);
  let problem = $state("");
  $effect(() => {
    const asked = month;
    const cells = monthWeeks(asked).flat();
    engine.call("calendar_events", { from: addDays(cells[0]!, -1), to: addDays(cells.at(-1)!, 1), refresh: false }).then(
      (answer) => {
        if (asked !== month) return;
        events = answer.events;
        problem = answer.problem ?? "";
      },
      (error) => (problem = `Can't read the calendar. ${reason(error)}`),
    );
  });
  /** The note moved by key, to be focused again on its new day. Not state: it is read only as a button appears. */
  let wanted = "";
  const dateOf = (row: Row) => row.values.find((one) => one.name === property && dayNumber(one.value) !== null)?.value;
  const days = $derived.by(() => {
    const map = new Map<string, Row[]>();
    for (const row of rows) {
      const day = dateOf(row);
      if (day) map.set(day, [...(map.get(day) ?? []), row]);
    }
    return map;
  });
  const heading = $derived(new Date(`${month}-01T00:00:00`).toLocaleDateString(undefined, { month: "long", year: "numeric" }));
  const steps: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

  function key(event: KeyboardEvent, row: Row, day: string) {
    const by = event.altKey ? steps[event.key] : undefined;
    if (!by) return;
    event.preventDefault();
    const next = dayText(dayNumber(day)! + by);
    month = next.slice(0, 7);
    wanted = row.path;
    onwrite(row.path, property, next);
  }
</script>

<div class="head">
  <button class="round" aria-label="Previous month" title="Previous month" onclick={() => (month = addMonths(month, -1))}>{@html icons.chevronLeft}</button>
  <h2 aria-live="polite">{heading}</h2>
  <button class="round" aria-label="Next month" title="Next month" onclick={() => (month = addMonths(month, 1))}>{@html icons.chevronRight}</button>
  <button onclick={() => (month = today().slice(0, 7))}>Today</button>
  <p>Drag a note to another day, or press Alt and an arrow key on it.</p>
</div>

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<div class="grid">
  {#each ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] as name (name)}<div class="weekday">{name}</div>{/each}
  {#each monthWeeks(month).flat() as day (day)}
    <div class={["day", { outside: !day.startsWith(month), today: day === today() }]} data-drop={day}>
      <span class="number" aria-current={day === today() ? "date" : undefined}>{Number(day.slice(8))}</span>
      {#each eventsBetween(events, day, day) as { event }}
        <span class="event" title={`${timeOf(event)}, ${event.title}`}>{event.title || "Untitled event"}</span>
      {/each}
      {#each days.get(day) ?? [] as row (row.path)}
        <button
          class="item"
          title={row.path}
          aria-label="{title(row.path)}, {day}"
          onclick={() => onopen(row.path)}
          onkeydown={(event) => key(event, row, day)}
          {@attach draggable((_, under) => under && under !== day && onwrite(row.path, property, under))}
          {@attach (button) => {
            if (row.path !== wanted) return;
            wanted = "";
            (button as HTMLElement).focus();
          }}
        >{title(row.path)}</button>
      {/each}
    </div>
  {/each}
</div>

<Undated rows={rows.filter((row) => !dateOf(row))} {property} {onopen} {onwrite} />

<style>
  .head { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); margin-bottom: var(--sm); }
  h2 { min-width: 160px; margin: 0; text-align: center; font: 600 16px var(--font-ui); }
  p { margin: 0 0 0 auto; color: var(--muted); font-size: 12px; }
  .round { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; }
  .round :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .grid { display: grid; grid-template-columns: repeat(7, minmax(72px, 1fr)); gap: 1px; min-width: 520px; border: 1px solid var(--border); background: var(--border); }
  .weekday { padding: var(--xs); background: var(--surface); color: var(--muted); font-size: 12px; }
  .day { display: flex; flex-direction: column; gap: var(--xs); min-width: 0; min-height: 88px; padding: var(--xs); background: var(--surface); }
  .outside .number { opacity: 0.6; }
  .number { align-self: flex-start; min-width: 22px; padding: 0 var(--xs); border-radius: 11px; text-align: center; font-size: 12px; color: var(--muted); }
  .today .number { background: var(--fill); color: var(--on-fill); }
  .problem { margin: 0 0 var(--sm); color: var(--error); }
  .event { overflow: hidden; padding: 0 var(--xs); color: var(--muted); white-space: nowrap; text-overflow: ellipsis; font-size: 12px; }
  .item { position: relative; overflow: hidden; height: auto; min-height: 24px; padding: 0 var(--xs); white-space: nowrap; text-overflow: ellipsis; text-align: left; font-size: 12px; touch-action: none; cursor: grab; }
  @media (pointer: coarse) {
    .round { width: 44px; height: 44px; }
    .item, .head button { min-height: 44px; }
  }
</style>
