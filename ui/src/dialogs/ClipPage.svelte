<script lang="ts">
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import type { Clip } from "./clip";

  let { clip, onclip, onclose }: {
    clip: Clip;
    onclip: (address: string, wholePage: boolean) => void;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let address = $state(clip.url);
  let wholePage = $state(false);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    onclip(address, wholePage);
  }
</script>

<Floating heading="Clip web page" {onclose}>
  {#snippet children(close)}
    <form onsubmit={submit}>
      <!-- svelte-ignore a11y_autofocus (the dialog is for this field) -->
      <input type="url" aria-label="Web address" placeholder="https://" spellcheck="false" autofocus required readonly={clip.busy} bind:value={address} />
      <fieldset disabled={clip.busy}>
        <legend class="said">What to keep</legend>
        <label><input type="radio" bind:group={wholePage} value={false} />Article only</label>
        <label><input type="radio" bind:group={wholePage} value={true} />Whole page</label>
      </fieldset>
      {#if clip.busy}
        <p role="status">Clipping… This can take a minute. You can close this and keep working.</p>
      {:else if clip.problem}
        <p class="problem" role="alert">{@html icons.warning}<span>{clip.problem}</span></p>
      {/if}
      <div class="actions">
        <button class="action primary" disabled={clip.busy}>Clip</button>
        <button class="action" type="button" onclick={close}>Close</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  input[type="url"] { height: 44px; border-radius: var(--radius-md); font-size: 16px; }
  fieldset { display: flex; flex-wrap: wrap; gap: var(--md); margin: var(--sm) 0 0; padding: 0; border: 0; }
  label { display: flex; align-items: center; gap: var(--sm); min-height: 44px; cursor: pointer; }
  input[type="radio"] { width: 16px; height: 16px; margin: 0; accent-color: var(--accent); }
  p { margin: var(--sm) 0 0; }
  p[role="status"] { color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); margin-top: var(--md); }
</style>
