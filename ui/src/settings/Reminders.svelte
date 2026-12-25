<!-- Windows reminders of dated tasks. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Reminders } from "../../../contract/types/Reminders";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";

  let { engine }: { engine: Engine } = $props();

  let saved = $state.raw<Reminders>();
  let on = $state(false);
  let time = $state("09:00");
  let problem = $state("");
  let busy = $state(false);

  const show = (answer: Reminders) => ((saved = answer), (on = answer.on), (time = answer.time));

  onMount(() => {
    engine.call("reminders", {}).then(show, (error) => (problem = `Can't read the reminders. ${reason(error)}`));
  });

  async function save() {
    if (!saved || busy) return;
    // An emptied time field means nothing: the saved time stands.
    if (!time) time = saved.time;
    if (on === saved.on && time === saved.time) return;
    busy = true;
    problem = "";
    try {
      show(await engine.call("set_reminders", { on, time }));
    } catch (error) {
      problem = `Not saved. ${reason(error)}`;
      on = saved.on;
    }
    busy = false;
  }
</script>

<h3>Reminders</h3>
{#if saved}
  <label class="switch">
    <input type="checkbox" role="switch" bind:checked={on} disabled={busy} onchange={() => void save()} />
    Remind me of dated tasks
  </label>
  <p>Windows shows the task's text, also on the lock screen, and shows it even when RNotes is closed.</p>
  <label class="time">Time of day
    <input type="time" bind:value={time} onblur={() => void save()} onkeydown={(event) => event.key === "Enter" && void save()} />
  </label>
  {#if saved.on}<p role="status">{saved.scheduled} {saved.scheduled === 1 ? "reminder" : "reminders"} waiting</p>{/if}
  {#if saved.problem}<p class="problem" role="alert">{saved.problem}</p>{/if}
{/if}
{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<style>
  h3 { margin: var(--lg) 0 var(--sm); font-size: 14px; font-weight: 650; }
  label { display: flex; align-items: center; gap: var(--sm); min-height: 32px; }
  .switch input { flex: none; width: 16px; height: 16px; margin: 0; accent-color: var(--fill); }
  .time { justify-content: space-between; color: var(--muted); }
  .time input { width: auto; color: var(--text); }
  p { margin: var(--sm) 0; color: var(--muted); overflow-wrap: anywhere; }
  p.problem { color: var(--error); }
  @media (pointer: coarse) { label, input { min-height: 44px; } }
</style>
