<!-- A new dashboard: its name. Widgets are added on the dashboard itself. -->
<script lang="ts">
  import { onMount } from "svelte";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import type { ViewStore } from "./store";

  let { store, onmade, onclose }: {
    store: ViewStore;
    onmade: (name: string) => void;
    onclose: () => void;
  } = $props();

  let name = $state("");
  let problem = $state("");
  let asking = false;

  onMount(() => void store.load());

  async function submit(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    const wanted = name.trim();
    if (!wanted) return void (problem = "Type a name.");
    if (asking) return;
    asking = true;
    let taken = false;
    const failed = await store.changeBoards((all) => {
      taken = all.some((one) => one.name.toLowerCase() === wanted.toLowerCase());
      return taken ? all : [...all, { name: wanted, widgets: [] }];
    });
    asking = false;
    if (taken) return void (problem = `There is already a dashboard named “${wanted}”.`);
    if (failed) return void (problem = failed);
    close();
    onmade(wanted);
  }
</script>

<Floating heading="New dashboard" {onclose}>
  {#snippet children(close)}
    <form onsubmit={(event) => submit(event, close)}>
      <!-- svelte-ignore a11y_autofocus (the dialog is for this field) -->
      <label>Name <input type="text" spellcheck="false" autofocus bind:value={name} oninput={() => (problem = "")} /></label>
      <p class="problem" role="alert">{#if problem}{@html icons.warning}<span>{problem}</span>{/if}</p>
      <div class="actions">
        <button class="action primary">Create</button>
        <button class="action" type="button" onclick={close}>Cancel</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  label { display: flex; flex-direction: column; gap: var(--xs); color: var(--muted); }
  input { color: var(--text); }
  p { min-height: 20px; margin: var(--sm) 0 var(--md); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
  @media (pointer: coarse) {
    input, .actions button { min-height: 44px; }
  }
</style>
