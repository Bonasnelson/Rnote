<!-- The linked calendar's events of some days, each able to become a meeting note. Nothing when no calendar is linked.
     All of the text comes from a server, so it is only ever shown as text. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Calendar } from "../../../contract/types/Calendar";
  import type { CalendarEvent } from "../../../contract/types/CalendarEvent";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { addDays, makeNote } from "../plan/logic";
  import { dayLabel, eventsBetween, meetingPath, meetingText, timeOf, type Placed } from "./logic";

  let { engine, from, to, onopen, onfound }: {
    engine: Engine;
    from: string;
    to: string;
    onopen: (path: string) => void;
    onfound?: (events: Placed[]) => void;
  } = $props();

  let answer = $state.raw<Calendar>();
  let problem = $state("");
  let busy = $state(false);
  let making = false;
  const found = $derived(eventsBetween(answer?.events ?? [], from, to));
  $effect(() => onfound?.(found));

  async function read(refresh = false) {
    busy = true;
    problem = "";
    try {
      // A day wider on each side: an event is placed by its local day, not the calendar's.
      answer = await engine.call("calendar_events", { from: addDays(from, -1), to: addDays(to, 1), refresh });
    } catch (error) {
      problem = `Can't read the calendar. ${reason(error)}`;
    }
    busy = false;
  }
  onMount(() => void read());

  async function meet(event: CalendarEvent) {
    if (making) return;
    making = true;
    problem = "";
    try {
      const path = meetingPath(event);
      await makeNote(engine, path, meetingText(event));
      onopen(path);
    } catch (error) {
      problem = `Meeting note not made. ${reason(error)}`;
    }
    making = false;
  }
</script>

{#if answer?.linked || problem}
  <details open>
    <summary>Events ({found.length})</summary>
    {#if problem || answer?.problem}<p class="problem" role="alert">{problem || answer?.problem}</p>{/if}
    <ul>
      {#each found as { event, day }}
        <li>
          <span class="what">
            {event.title || "Untitled event"}
            <small>{[dayLabel(day), timeOf(event), event.location].filter(Boolean).join(", ")}</small>
          </span>
          <button class="action" aria-label={`Meeting note for ${event.title || "untitled event"}`} onclick={() => void meet(event)}>Meeting note</button>
        </li>
      {:else}
        <li class="none">No events.</li>
      {/each}
    </ul>
    <button class="action" disabled={busy} onclick={() => void read(true)}>{busy ? "Refreshing…" : "Refresh"}</button>
  </details>
{/if}

<style>
  summary { padding: var(--xs) 0; font-weight: 700; cursor: pointer; }
  ul { margin: 0 0 var(--sm); padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: var(--sm); padding: var(--xs) 0; border-bottom: 1px solid var(--border); }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  small, .none { color: var(--muted); }
  small { display: block; }
  .action { flex: none; }
  @media (pointer: coarse) { summary, button { min-height: 44px; } }
</style>
