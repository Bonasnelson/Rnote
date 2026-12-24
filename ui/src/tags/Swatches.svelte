<!-- The six tag colours, one of them chosen. -->
<script lang="ts">
  import type { TagColor } from "../start/shell";

  let { value, onpick }: { value: TagColor; onpick: (color: TagColor) => void } = $props();

  const colors: TagColor[] = ["blue", "green", "orange", "red", "pink", "purple"];
</script>

<div class="swatches" role="group" aria-label="Colour">
  {#each colors as color (color)}
    {const label = color[0]!.toUpperCase() + color.slice(1)}
    <button
      type="button"
      aria-label={label}
      title={label}
      aria-pressed={color === value}
      style="--tag: var(--tag-{color})"
      onclick={() => onpick(color)}
    ></button>
  {/each}
</div>

<style>
  .swatches { display: flex; flex-wrap: wrap; gap: var(--sm); }
  button {
    width: 24px;
    height: 24px;
    min-height: 0;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--tag);
    cursor: pointer;
  }
  button:hover { background: var(--tag); transform: scale(1.12); }
  button[aria-pressed="true"] { box-shadow: 0 0 0 2px var(--surface), 0 0 0 4px var(--tag); }
</style>
