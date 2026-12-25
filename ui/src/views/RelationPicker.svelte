<!-- The notes a relation of one record links to. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { title } from "../files/tree";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { leads, linkTo, written } from "./logic";

  let { engine, heading, target, value, onpick, onclose }: {
    engine: Engine;
    heading: string;
    /** The note type the relation links to. */
    target: string;
    /** What is written in the note now. */
    value: string;
    onpick: (value: string | null) => void;
    onclose: () => void;
  } = $props();

  type Choice = { link: string; label: string; detail: string };
  let choices = $state.raw<Choice[]>();
  let picked = $state<string[]>([]);
  let search = $state("");
  let problem = $state("");

  onMount(() => {
    engine.call("records", {}).then(
      (answer) => {
        if (answer.state !== "ready") return void (problem = "The notes are still being read. Close this and try again.");
        const found = answer.value.filter((row) => row.note_type.toLowerCase() === target.toLowerCase());
        // What is written stays as written, also a link that leads to no such note.
        const kept = written(value).map((one) => ({ ...one, path: found.find((row) => leads(one.name, row.path))?.path }));
        picked = kept.map((one) => one.link);
        const taken = new Set(kept.map((one) => one.path));
        choices = [
          ...kept.map((one) => ({ link: one.link, label: one.path ? title(one.path) : one.name, detail: one.path ?? `not a ${target} note` })),
          ...found.flatMap((row) => {
            const link = taken.has(row.path) ? null : linkTo(row.path);
            return link ? [{ link, label: title(row.path), detail: row.path }] : [];
          }),
        ];
      },
      (error) => (problem = reason(error)),
    );
  });

  const shown = $derived(choices?.filter((one) => one.detail.toLowerCase().includes(search.trim().toLowerCase()) || one.label.toLowerCase().includes(search.trim().toLowerCase())));
</script>

<Floating {heading} wide {onclose}>
  {#snippet children(close)}
    <!-- There before the list is, so the dialog opens with the focus here. -->
    <input type="search" aria-label="Find a note" placeholder="Find a note" bind:value={search} />
    {#if choices && shown}
      <ul>
        {#each shown as one (one.link)}
          <li>
            <label><input type="checkbox" bind:group={picked} value={one.link} /> <span>{one.label}</span> <small>{one.detail}</small></label>
          </li>
        {:else}
          <li class="note">{choices.length ? "No note matches." : `There are no ${target} notes yet.`}</li>
        {/each}
      </ul>
    {:else if !problem}
      <p class="note" role="status">Opening…</p>
    {/if}
    <p class="problem" role="alert">{#if problem}{@html icons.warning}<span>{problem}</span>{/if}</p>
    <div class="actions">
      <button class="action primary" disabled={!choices} onclick={() => { onpick(choices!.filter((one) => picked.includes(one.link)).map((one) => one.link).join(", ") || null); close(); }}>Done</button>
      <button class="action" onclick={close}>Cancel</button>
    </div>
  {/snippet}
</Floating>

<style>
  ul { max-height: 45vh; margin: var(--sm) 0; padding: 2px; overflow-y: auto; list-style: none; }
  label { display: flex; align-items: center; gap: var(--sm); min-height: 36px; }
  label input { flex: none; width: 16px; height: 16px; accent-color: var(--accent); }
  small { margin-left: auto; color: var(--muted); }
  .note { color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
  @media (pointer: coarse) {
    label, .actions button, input[type="search"] { min-height: 44px; }
    label input { width: 24px; height: 24px; }
  }
</style>
