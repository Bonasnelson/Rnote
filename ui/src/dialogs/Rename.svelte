<script lang="ts">
  import Floating from "../theme/Floating.svelte";

  let { current, check, onclose }: {
    current: string;
    /** What is wrong with the name, or null to take it. */
    check: (name: string) => Promise<string | null>;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let name = $state(current);
  let problem = $state("");
  let asking = false;

  /** All of the name is selected, so typing replaces it. */
  const select = (input: HTMLInputElement) => void queueMicrotask(() => input.select());

  async function submit(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    if (asking) return;
    asking = true;
    const found = await check(name);
    asking = false;
    if (found === null) close();
    else problem = found;
  }
</script>

<Floating heading="Rename" {onclose}>
  {#snippet children(close)}
    <form onsubmit={(event) => submit(event, close)}>
      <!-- svelte-ignore a11y_autofocus (the dialog is for this field) -->
      <input
        type="text"
        aria-label="Name"
        aria-describedby="rename-problem"
        aria-invalid={problem ? true : undefined}
        spellcheck="false"
        autofocus
        {@attach select}
        bind:value={name}
        oninput={() => (problem = "")}
      />
      <p id="rename-problem" class="problem" role="alert">{problem}</p>
      <div class="actions">
        <button class="action primary">Rename</button>
        <button class="action" type="button" onclick={close}>Cancel</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  input { width: 100%; }
  p { margin: var(--sm) 0 var(--lg); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
</style>
