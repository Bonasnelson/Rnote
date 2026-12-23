<script lang="ts">
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { nameProblem, newNotePath } from "./problems";

  let { folders, folder, create, oncreated, onclose }: {
    folders: string[];
    folder: string;
    create: (path: string) => Promise<void>;
    oncreated: (path: string) => void;
    onclose: () => void;
  } = $props();

  let name = $state("");
  // svelte-ignore state_referenced_locally
  let target = $state(folder);
  let problem = $state("");
  let busy = false;

  async function submit(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    if (busy) return;
    const made = newNotePath(target, name);
    if ("problem" in made) return void (problem = made.problem);
    busy = true;
    try {
      await create(made.path);
      close();
      oncreated(made.path);
    } catch (error) {
      problem = nameProblem(error, made.path);
    } finally {
      busy = false;
    }
  }
</script>

<Floating heading="New note" {onclose}>
  {#snippet children(close)}
    <form onsubmit={(event) => submit(event, close)}>
      <label>
        Name
        <input
          bind:value={name}
          oninput={() => (problem = "")}
          autocomplete="off"
          spellcheck="false"
          aria-invalid={!!problem}
          aria-describedby="name-problem"
        />
      </label>
      <p id="name-problem" class="problem" aria-live="polite">
        {#if problem}{@html icons.warning}{problem}{/if}
      </p>
      <label>
        Folder
        <select bind:value={target}>
          <option value="">Notes folder</option>
          {#each folders as path (path)}
            <option value={path}>{path}</option>
          {/each}
        </select>
      </label>
      <div class="buttons">
        <button type="button" class="action" onclick={close}>Cancel</button>
        <button class="action primary">Create</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  label { display: flex; flex-direction: column; gap: var(--xs); }
  .problem { margin: var(--xs) 0 var(--sm); min-height: 19px; }
  .buttons { display: flex; justify-content: flex-end; gap: var(--sm); margin-top: var(--lg); }
</style>
