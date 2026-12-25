<!-- A new view: its name, and the type of note it shows. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { NoteType } from "../../../contract/types/NoteType";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import type { ViewStore } from "./store";

  let { engine, store, onmade, onclose }: {
    engine: Engine;
    store: ViewStore;
    onmade: (name: string) => void;
    onclose: () => void;
  } = $props();

  let types = $state.raw<NoteType[]>([]);
  let name = $state("");
  let type = $state("");
  let problem = $state("");
  let asking = false;

  onMount(() => {
    void store.load();
    engine.call("note_types", {}).then(
      (list) => {
        types = list.types;
        type = list.types[0]?.name ?? "";
        problem = list.problem ?? "";
      },
      (error) => (problem = reason(error)),
    );
  });

  async function submit(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    const wanted = name.trim();
    if (!wanted) return void (problem = "Type a name.");
    if (!type || asking) return;
    asking = true;
    let taken = false;
    const failed = await store.change((all) => {
      taken = all.some((one) => one.name.toLowerCase() === wanted.toLowerCase());
      if (taken) return all;
      const query = { note_type: type, filter: null, sort: [], group: null };
      return [...all, { name: wanted, layout: "table", query, columns: [], date: null, end: null }];
    });
    asking = false;
    if (taken) return void (problem = `There is already a view named “${wanted}”.`);
    if (failed) return void (problem = failed);
    close();
    onmade(wanted);
  }
</script>

<Floating heading="New view" {onclose}>
  {#snippet children(close)}
    <form onsubmit={(event) => submit(event, close)}>
      <!-- svelte-ignore a11y_autofocus (the dialog is for this field) -->
      <label>Name <input type="text" spellcheck="false" autofocus bind:value={name} oninput={() => (problem = "")} /></label>
      <label>
        Shows notes of type
        <select bind:value={type}>
          {#each types as one (one.name)}<option value={one.name}>{one.name}</option>{/each}
        </select>
      </label>
      <p class="problem" role="alert">{#if problem}{@html icons.warning}<span>{problem}</span>{/if}</p>
      <div class="actions">
        <button class="action primary" disabled={!type}>Create</button>
        <button class="action" type="button" onclick={close}>Cancel</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  label { display: flex; flex-direction: column; gap: var(--xs); margin-bottom: var(--sm); color: var(--muted); }
  input, select { color: var(--text); }
  p { min-height: 20px; margin: var(--sm) 0 var(--md); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
  @media (pointer: coarse) {
    input, select, .actions button { min-height: 44px; }
  }
</style>
