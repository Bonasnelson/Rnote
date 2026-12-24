<script lang="ts">
  import type { TagColor } from "../start/shell";
  import { icons } from "../theme/icons";

  let { name, color = "blue", onpick, onremove }: {
    name: string;
    color?: TagColor;
    /** Makes the name a button, which asks for another colour. */
    onpick?: (anchor: HTMLElement) => void;
    onremove?: () => void;
  } = $props();
</script>

<span class="chip" style="background: var(--tag-{color})">
  {#if onpick}
    <button type="button" class="name pick" aria-label="Colour of tag {name}" title={name} onclick={(event) => onpick(event.currentTarget)}>{name}</button>
  {:else}
    <span class="name" title={name}>{name}</span>
  {/if}
  {#if onremove}
    <button type="button" class="remove" aria-label="Remove tag {name}" title="Remove tag {name}" onclick={onremove}>
      {@html icons.dismiss}
    </button>
  {/if}
</span>

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    max-width: 100%;
    height: 24px;
    padding: 0 var(--sm);
    border-radius: var(--radius-pill);
    color: var(--on-tag);
    transition: background-color var(--base) ease-out;
    font: 650 12px/1.4 var(--font-ui);
    white-space: nowrap;
  }
  .chip:has(.remove) {
    padding-right: 0;
  }
  .name {
    max-width: 24ch;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  button {
    border: 0;
    border-radius: var(--radius-pill);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .pick {
    padding: 0;
  }
  .pick:hover {
    text-decoration: underline;
    background: none;
  }
  .remove {
    display: inline-grid;
    place-items: center;
    width: 24px;
    height: 24px;
    padding: 0;
  }
  button :global(svg) {
    width: 12px;
    height: 12px;
    fill: currentColor;
  }
  .remove:hover {
    background: color-mix(in srgb, var(--on-tag) 18%, transparent);
  }
</style>
