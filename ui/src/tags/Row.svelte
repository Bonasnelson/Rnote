<!-- The tags of the note on screen, under its title. -->
<script lang="ts">
  import Floating from "../theme/Floating.svelte";
  import type { TagColor } from "../start/shell";
  import Chip from "./Chip.svelte";
  import { pickChoices } from "./pick";
  import Swatches from "./Swatches.svelte";
  import { colorOf } from "./tally";

  let { tags, editable, locked, known, colors, zoom, onadd, onremove, oncolor }: {
    tags: string[];
    /** False when the note writes its tags in a form that is left alone. */
    editable: boolean;
    locked: boolean;
    /** Tags of every note, for the picker. */
    known: string[];
    /** By the tag's name in lower case. */
    colors: Record<string, TagColor>;
    zoom: number;
    onadd: (name: string) => void;
    onremove: (name: string) => void;
    oncolor: (name: string, color: TagColor) => void;
  } = $props();

  /** The open box: adding a tag, or choosing the colour of one. */
  let box = $state.raw<{ anchor: HTMLElement; tag?: string }>();
  let typed = $state("");
  /** Picked in the box for a new tag; unset, a name keeps the colour it had. */
  let chosen = $state<TagColor>();
  const choices = $derived(pickChoices(known, tags, typed));

  function ask(anchor: HTMLElement, tag?: string) {
    typed = "";
    chosen = undefined;
    box = { anchor, tag };
  }
  function add(name: string, close: () => void) {
    // Closed first: the dialog gives the focus back, then the note takes it.
    close();
    if (name === choices.create && chosen) oncolor(name, chosen);
    onadd(name);
  }
</script>

{#if !editable}
  <p class="odd" style:--zoom={zoom}>The tags of this note are written in a form RNotes does not change. Edit them in the note.</p>
{:else if tags.length > 0 || !locked}
  <div class="tags" style:--zoom={zoom} role="group" aria-label="Tags of this note">
    {#each tags as name (name)}
      <Chip
        {name}
        color={colorOf(colors, name)}
        onpick={(anchor) => ask(anchor, name)}
        onremove={locked ? undefined : () => onremove(name)}
      />
    {/each}
    {#if !locked}
      <button type="button" class="add" onclick={(event) => ask(event.currentTarget)}>Add tag</button>
    {/if}
  </div>
{/if}

{#if box}
  {const tag = $derived(box?.tag)}
  <Floating heading={tag ? `Colour of ${tag}` : "Add tag"} anchor={box.anchor} onclose={() => (box = undefined)}>
    {#snippet children(close)}
      {#if tag}
        <Swatches
          value={colorOf(colors, tag)}
          onpick={(color) => {
            close();
            oncolor(tag, color);
          }}
        />
      {:else}
        <form
          onsubmit={(event) => {
            event.preventDefault();
            const name = choices.match ?? choices.create;
            if (name) add(name, close);
          }}
        >
          <!-- svelte-ignore a11y_autofocus (the box is opened in order to type in it) -->
          <input bind:value={typed} autofocus autocomplete="off" spellcheck="false" aria-label="Tag name" placeholder="Tag name" />
          {#if choices.error}<p class="error" role="alert">{choices.error}</p>{/if}
          {#if choices.tags.length > 0}
            <div class="known">
              {#each choices.tags as name (name)}
                <button type="button" style="color: var(--tag-{colorOf(colors, name)}); background: var(--tag-{colorOf(colors, name)}-wash)" onclick={() => add(name, close)}>{name}</button>
              {/each}
            </div>
          {/if}
          {#if choices.create}
            <Swatches value={chosen ?? colorOf(colors, choices.create)} onpick={(color) => (chosen = color)} />
            <button type="submit" class="action primary">Create “{choices.create}”</button>
          {/if}
        </form>
      {/if}
    {/snippet}
  </Floating>
{/if}

<style>
  /* Starts where the note's title does, at every zoom. Many tags scroll rather than push the text away. */
  .tags, .odd { flex: none; margin: 0; padding: var(--sm) calc(72px * var(--zoom)) 0; }
  .tags { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); max-height: 40%; overflow-y: auto; }
  .odd { color: var(--muted); }
  .add { border-color: transparent; color: var(--muted); }
  form { display: flex; flex-direction: column; gap: var(--md); }
  .known { display: flex; flex-wrap: wrap; gap: var(--sm); }
  .known button { border: 0; max-width: 100%; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .error { margin: 0; color: var(--error); }
</style>
