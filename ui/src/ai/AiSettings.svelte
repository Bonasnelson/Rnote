<!-- Where the optional AI runs. Nothing is sent anywhere until a choice other than Off is saved. -->
<script lang="ts">
  import { reason } from "../files/problems";
  import { icons } from "../theme/icons";
  import type { AiStore } from "./store";

  let { store }: { store: AiStore } = $props();

  // svelte-ignore state_referenced_locally
  const state_ = store.state;
  const saved = $derived($state_.settings);
  let provider = $derived(saved?.provider ?? "off");
  let localModel = $derived(saved?.localModel ?? "");
  let cloudModel = $derived(saved?.cloudModel ?? "");
  let key = $state("");
  let models = $state.raw<string[]>([]);
  let missing = $state("");
  let busy = $state(false);
  const changed = $derived(!!saved && (provider !== saved.provider || localModel !== saved.localModel || cloudModel !== saved.cloudModel || key.trim() !== ""));

  $effect(() => {
    if (provider !== "local") return;
    missing = "";
    store.models().then(
      (found) => (models = found),
      (error) => (missing = reason(error)),
    );
  });

  async function save(remove = false) {
    busy = true;
    if (await store.configure({ provider, localModel, cloudModel: cloudModel.trim() }, key, remove)) key = "";
    busy = false;
  }
</script>

<h3>AI</h3>
{#if saved}
  <label>Where it runs
    <select value={provider} onchange={(event) => (provider = event.currentTarget.value as typeof provider)}>
      <option value="off">Off</option>
      <option value="local">On this PC (Ollama)</option>
      <option value="cloud">Claude</option>
    </select>
  </label>
  {#if provider === "local"}
    <label>Model
      <select value={localModel} onchange={(event) => (localModel = event.currentTarget.value)}>
        <option value="">The first one Ollama has</option>
        {#each models as model (model)}<option value={model}>{model}</option>{/each}
        {#if localModel && !models.includes(localModel)}<option value={localModel}>{localModel}</option>{/if}
      </select>
    </label>
    {#if missing}<p class="problem" role="alert">{@html icons.warning}<span>{missing}</span></p>{/if}
  {:else if provider === "cloud"}
    <p class="note">
      Using Claude sends text to Anthropic: the text you select, the open note, note names, or parts of up to eight notes. Your key is kept in the
      Windows Credential Manager. The usual model does not work for accounts with zero data retention.
    </p>
    <label>Key
      <input type="password" autocomplete="off" spellcheck="false" bind:value={key} placeholder={saved.hasKey ? "A key is saved" : ""} />
    </label>
    <label>Model (optional)
      <input type="text" spellcheck="false" bind:value={cloudModel} placeholder="The usual one" />
    </label>
  {/if}
  {#if changed || saved.hasKey}
    <div class="actions">
      {#if saved.hasKey && provider === "cloud"}<button class="action" disabled={busy} onclick={() => void save(true)}>Remove saved key</button>{/if}
      {#if changed}<span class="note" role="status">Not saved</span><button class="action primary" disabled={busy} onclick={() => void save()}>Save AI settings</button>{/if}
    </div>
  {/if}
{/if}
{#if $state_.error}<p class="problem" role="alert">{@html icons.warning}<span>{$state_.error}</span></p>{/if}

<style>
  h3 { margin: var(--lg) 0 var(--sm); font-size: 14px; font-weight: 650; }
  label { display: flex; flex-direction: column; gap: var(--xs); margin: var(--sm) 0; color: var(--muted); }
  input, select { color: var(--text); }
  .note { margin: var(--sm) 0; color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; align-items: center; gap: var(--sm); }
  @media (pointer: coarse) {
    input, select, button { min-height: 44px; }
  }
</style>
