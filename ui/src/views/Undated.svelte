<!-- The records a calendar or a timeline cannot place, with a field to give them a date. -->
<script lang="ts">
  import type { Record as Row } from "../../../contract/types/Record";
  import { title } from "../files/tree";

  let { rows, property, onopen, onwrite }: {
    rows: Row[];
    property: string;
    onopen: (path: string) => void;
    onwrite: (path: string, property: string, value: string | null) => void;
  } = $props();
</script>

{#if rows.length}
  <h2>No date <span>{rows.length}</span></h2>
  <ul>
    {#each rows as row (row.path)}
      {const written = $derived(row.values.find((one) => one.name === property)?.value)}
      <li>
        <button title={row.path} onclick={() => onopen(row.path)}>{title(row.path)}</button>
        {#if written}<span>“{written}” is not a date</span>{/if}
        <input type="date" aria-label="{property} of {title(row.path)}" onchange={(event) => event.currentTarget.value && onwrite(row.path, property, event.currentTarget.value)} />
      </li>
    {/each}
  </ul>
{/if}

<style>
  h2 { margin: var(--lg) 0 var(--sm); font: 600 14px var(--font-ui); }
  h2 span, li span { color: var(--muted); font-weight: 500; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); padding: var(--xs) 0; }
  input { width: auto; margin-left: auto; }
  @media (pointer: coarse) {
    button, input { min-height: 44px; }
  }
</style>
