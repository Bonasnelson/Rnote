<!-- Today's habits, the running time, and the week's time per label, all kept in the daily notes. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { LogChange } from "../../../contract/types/LogChange";
  import type { Logs } from "../../../contract/types/Logs";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { today } from "../views/logic";
  import { clockNow, habitList, running, spent, startSteps } from "./habits";
  import { addDays } from "./logic";
  import "./plan.css";

  let { engine, onlog, onclose }: {
    engine: Engine;
    /** Writes one entry, or says why not. */
    onlog: (date: string, change: LogChange) => Promise<string | null>;
    onclose: () => void;
  } = $props();

  const day = today();
  let logs = $state.raw<Logs>();
  let problem = $state("");
  let busy = $state(false);
  let habit = $state("");
  let label = $state("");
  /** A habit unticked while the window is open stays in the list. */
  let habits = $state.raw<{ name: string; done: boolean }[]>([]);
  const now = $derived(logs ? running(logs.days, day) : null);

  async function read() {
    try {
      // Habits and a running time are looked for over four weeks, time is added up over one.
      const [weeks, week] = await Promise.all([
        engine.call("logs", { from: addDays(day, -27), to: day }),
        engine.call("logs", { from: addDays(day, -6), to: day }),
      ]);
      logs = { days: weeks.days, totals: week.totals };
      habits = habitList([{ date: "", habits: habits.map((one) => one.name), times: [] }, ...weeks.days], day);
    } catch (error) {
      problem = `Can't read the daily notes. ${reason(error)}`;
    }
  }
  onMount(() => void read());

  async function write(steps: [string, LogChange][]) {
    if (busy) return false;
    busy = true;
    problem = "";
    let why: string | null = null;
    for (const [date, change] of steps) if ((why = await onlog(date, change))) break;
    await read();
    if (why) problem = why;
    busy = false;
    return !why;
  }

  function tick(event: Event & { currentTarget: HTMLInputElement }, name: string, done: boolean) {
    // The box follows what the note says, so a refused change leaves it as it was.
    event.currentTarget.checked = !done;
    void write([[day, { kind: "habit", name, done }]]);
  }

  async function add(event: SubmitEvent) {
    event.preventDefault();
    const name = habit.trim();
    if (name && (await write([[day, { kind: "habit", name, done: true }]]))) habit = "";
  }

  async function start(event: SubmitEvent) {
    event.preventDefault();
    const what = label.trim();
    if (what && (await write(startSteps(now, day, what, clockNow())))) label = "";
  }
</script>

<Floating heading="Habits and time" large {onclose}>
  {#snippet children(close)}
    <div class="plan">
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      <div class="rows">
        {#if logs}
          <h3>Today's habits</h3>
          <ul>
            {#each habits as one (one.name.toLowerCase())}
              <li>
                <label><input type="checkbox" checked={one.done} onchange={(event) => tick(event, one.name, event.currentTarget.checked)} /> {one.name}</label>
              </li>
            {:else}
              <li class="none">No habits yet. Add one below.</li>
            {/each}
          </ul>
          <form onsubmit={add}>
            <input aria-label="New habit" placeholder="New habit" maxlength="200" bind:value={habit} />
            <button class="action" disabled={busy || !habit.trim()}>Add and tick today</button>
          </form>

          <h3>Time</h3>
          {#if now}
            <div class="running">
              <p role="status">{now.label}, running since {now.start}{now.date === day ? "" : " yesterday"}</p>
              <button class="action" disabled={busy} onclick={() => void write([[now.date, { kind: "stop", at: clockNow() }]])}>Stop</button>
            </div>
          {/if}
          <form onsubmit={start}>
            <input aria-label="What to time" placeholder="What to time" maxlength="200" list="time-labels" bind:value={label} />
            <datalist id="time-labels">
              {#each logs.totals as total (total.label)}<option value={total.label}></option>{/each}
            </datalist>
            <button class="action" disabled={busy || !label.trim()}>Start</button>
          </form>

          <h3>Last 7 days</h3>
          <ul>
            {#each logs.totals as total (total.label)}
              <li class="total"><span>{total.label}</span> <small>{spent(total.minutes)}</small></li>
            {:else}
              <li class="none">No time written in the last 7 days.</li>
            {/each}
          </ul>
        {:else if !problem}
          <p class="none" role="status">Reading the daily notes…</p>
        {/if}
      </div>
      <div class="actions">
        {#if problem && !logs}<button class="action" onclick={() => ((problem = ""), void read())}>Try again</button>{/if}
        <button class="action" onclick={close}>Close</button>
      </div>
    </div>
  {/snippet}
</Floating>

<style>
  label { display: flex; flex: 1; align-items: center; gap: var(--sm); min-width: 0; min-height: 36px; overflow-wrap: anywhere; }
  label input { flex: none; width: 16px; height: 16px; margin: 0; accent-color: var(--fill); }
  form, .running { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); margin-bottom: var(--md); }
  form input { flex: 1; min-width: 160px; }
  .running p { flex: 1; margin: 0; overflow-wrap: anywhere; }
  .total { justify-content: space-between; min-height: 32px; overflow-wrap: anywhere; }
  @media (pointer: coarse) { label, input { min-height: 44px; } }
</style>
