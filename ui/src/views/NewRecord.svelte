<!-- A new note of a type, with the values it starts with. -->
<script lang="ts">
  import type { NoteType } from "../../../contract/types/NoteType";
  import type { Engine } from "../engine/engine";
  import { nameProblem } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { today } from "./logic";

  let { engine, kind, onadded, onclose }: {
    engine: Engine;
    kind: NoteType;
    onadded: (path: string) => void;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  const fields = kind.properties.filter((p) => p.kind !== "relation" && p.kind !== "rollup" && p.kind !== "formula");
  let name = $state("");
  let values = $state<Record<string, string>>({});
  let problem = $state("");
  let asking = false;

  async function submit(event: SubmitEvent, close: () => void) {
    event.preventDefault();
    const stem = name.trim().replace(/\.md$/i, "");
    if (!stem) return void (problem = "Type a name.");
    if (/[\\/]/.test(stem)) return void (problem = "A file name cannot contain / or \\.");
    if (asking) return;
    asking = true;
    const path = `${stem}.md`;
    try {
      const made = await engine.call("create_record", {
        noteType: kind.name,
        path,
        values: fields.flatMap((p) => (values[p.name]?.trim() ? [{ name: p.name, value: values[p.name].trim() }] : [])),
        today: today(),
      });
      onadded(made.path);
      close();
    } catch (error) {
      problem = nameProblem(error, path);
    }
    asking = false;
  }
</script>

<Floating heading="New {kind.name}" {onclose}>
  {#snippet children(close)}
    <form onsubmit={(event) => submit(event, close)}>
      <!-- svelte-ignore a11y_autofocus (the dialog is for these fields) -->
      <label>Name <input type="text" spellcheck="false" autofocus bind:value={name} oninput={() => (problem = "")} /></label>
      {#each fields as field (field.name)}
        <label class={{ check: field.kind === "checkbox" }}>
          {field.name}
          {#if field.kind === "status" || field.kind === "select"}
            <select bind:value={() => values[field.name] ?? "", (value) => (values[field.name] = value)}>
              <option value=""></option>
              {#each field.options as option (option)}<option value={option}>{option}</option>{/each}
            </select>
          {:else if field.kind === "checkbox"}
            <input type="checkbox" bind:checked={() => values[field.name] === "true", (on) => (values[field.name] = String(on))} />
          {:else}
            <input
              type={field.kind === "date" ? "date" : "text"}
              inputmode={field.kind === "number" ? "decimal" : field.kind === "url" ? "url" : undefined}
              spellcheck="false"
              bind:value={() => values[field.name] ?? "", (value) => (values[field.name] = value)}
              oninput={() => (problem = "")}
            />
          {/if}
        </label>
      {/each}
      <p class="problem" role="alert">{#if problem}{@html icons.warning}<span>{problem}</span>{/if}</p>
      <div class="actions">
        <button class="action primary">Create</button>
        <button class="action" type="button" onclick={close}>Cancel</button>
      </div>
    </form>
  {/snippet}
</Floating>

<style>
  form { max-height: 70vh; overflow-y: auto; padding: 2px; }
  label { display: flex; flex-direction: column; gap: var(--xs); margin-bottom: var(--sm); color: var(--muted); }
  .check { flex-direction: row; align-items: center; gap: var(--sm); min-height: 36px; }
  .check input { width: 16px; height: 16px; accent-color: var(--accent); }
  input, select { color: var(--text); }
  p { min-height: 20px; margin: var(--sm) 0 var(--md); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
  @media (pointer: coarse) {
    input:not([type="checkbox"]), select, .actions button { min-height: 44px; }
    .check { min-height: 44px; }
    .check input { width: 24px; height: 24px; }
  }
</style>
