<!-- The private address of a calendar. It is saved by the engine and never shown again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { today } from "../views/logic";

  let { engine }: { engine: Engine } = $props();

  let linked = $state<boolean>();
  let link = $state("");
  let problem = $state("");
  let busy = $state(false);

  onMount(() => {
    engine.call("calendar_events", { from: today(), to: today(), refresh: false }).then(
      (answer) => ((linked = answer.linked), (problem = answer.problem ?? "")),
      (error) => (problem = `Can't read the calendar. ${reason(error)}`),
    );
  });

  async function save(given: string) {
    if (busy) return;
    busy = true;
    problem = "";
    try {
      const answer = await engine.call("calendar_link", { link: given });
      linked = answer.linked;
      problem = answer.problem ?? "";
      link = "";
    } catch (error) {
      problem = `Not saved. ${reason(error)}`;
    }
    busy = false;
  }
</script>

<h3>Calendar</h3>
{#if linked}
  <div class="row">
    <span role="status">A calendar is linked</span>
    <button class="action" disabled={busy} onclick={() => void save("")}>Remove</button>
  </div>
{:else if linked === false}
  <form onsubmit={(event) => (event.preventDefault(), link.trim() && void save(link))}>
    <label>Private calendar address
      <input type="password" autocomplete="off" spellcheck="false" bind:value={link} />
    </label>
    <p>Google calls it “Secret address in iCal format”; Outlook, the published ICS link.</p>
    <div class="row end"><button class="action" disabled={busy || !link.trim()}>Link calendar</button></div>
  </form>
{/if}
{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<style>
  h3 { margin: var(--lg) 0 var(--sm); font-size: 14px; font-weight: 650; }
  label { display: flex; flex-direction: column; gap: var(--xs); color: var(--muted); }
  input { color: var(--text); }
  p { margin: var(--sm) 0; color: var(--muted); overflow-wrap: anywhere; }
  p.problem { color: var(--error); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: var(--sm); }
  .end { justify-content: flex-end; }
  @media (pointer: coarse) { input, button { min-height: 44px; } }
</style>
