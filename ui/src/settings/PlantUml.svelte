<!-- The jar that draws PlantUML diagrams. Only the desktop app can run it. -->
<script lang="ts">
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  const desktop = isTauri();
  let jar = $state<string | null>(null);
  let problem = $state("");

  onMount(() => {
    if (desktop) invoke<string | null>("plantuml_jar").then((found) => (jar = found), (error) => (problem = String(error)));
  });

  async function choose() {
    problem = "";
    try {
      // Answers the jar now remembered: the old one when the dialog is closed without a choice.
      jar = await invoke<string | null>("plantuml_choose");
    } catch (error) {
      problem = `Can't use that file. ${error}`;
    }
  }
</script>

{#if desktop}
  <h3>PlantUML diagrams</h3>
  <div>
    <p>{jar ?? "No plantuml.jar chosen"}</p>
    <button class="action" onclick={choose}>{jar ? "Change jar" : "Choose jar"}</button>
  </div>
  <p>Needs Java. Diagrams are drawn on this computer.</p>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
{/if}

<style>
  h3 { margin: var(--lg) 0 var(--sm); font-size: 14px; font-weight: 650; }
  div { display: flex; align-items: flex-start; gap: var(--sm); }
  div p { flex: 1; min-width: 0; margin: 0; padding: var(--sm) 12px; border-radius: var(--radius-sm); background: var(--panel); }
  button { flex: none; }
  p { margin: var(--sm) 0; color: var(--muted); overflow-wrap: anywhere; }
  p.problem { color: var(--error); }
</style>
