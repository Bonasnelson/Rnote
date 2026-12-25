<!-- Records as cards: a board with a column for each group, or a gallery. -->
<script lang="ts">
  import type { PropertyDef } from "../../../contract/types/PropertyDef";
  import type { Record as Row } from "../../../contract/types/Record";
  import { title } from "../files/tree";
  import { draggable } from "./drag";
  import { facts } from "./logic";

  let { sections, columns, board, movable = false, onopen, onmove }: {
    sections: { key: string; label: string | null; count: number; rows: Row[] }[];
    columns: PropertyDef[];
    board: boolean;
    /** Whether a card can be moved to another column, which writes the grouping property. */
    movable?: boolean;
    onopen: (path: string) => void;
    onmove: (path: string, value: string | null) => void;
  } = $props();

  function move(path: string, from: string, to: string | undefined) {
    if (to !== undefined && to !== from) onmove(path, to || null);
  }
  /** Where a card can go: every column, and "No value" even while it is not drawn. */
  const places = $derived([...new Set([...sections.map((section) => section.key), ""])]);
</script>

<div class={board ? "board" : "gallery"}>
  {#each sections as section (section.key)}
    <section data-drop={board && movable ? section.key : undefined} aria-label={section.label ?? "Notes"}>
      {#if section.label !== null}<h2>{section.label} <span>{section.count}</span></h2>{/if}
      <ul>
        {#each section.rows as row (row.path)}
          <li class={{ movable: board && movable }} {@attach board && movable ? draggable((_, under) => move(row.path, section.key, under)) : undefined}>
            <button class="open" title={row.path} onclick={() => onopen(row.path)}>{title(row.path)}</button>
            {#each facts(row, columns) as fact (fact.name)}
              <p><span>{fact.name}</span> {fact.text}</p>
            {/each}
            {#if row.blocked_by.length}<p class="mark">Blocked by {row.blocked_by.map((path) => title(path)).join(", ")}</p>{/if}
            {#if row.cycle}<p class="mark">Depends on itself</p>{/if}
            {#if board && movable}
              <select aria-label="Move {title(row.path)} to" value={section.key} onchange={(event) => move(row.path, section.key, event.currentTarget.value)}>
                {#each places as place (place)}<option value={place}>{place || "No value"}</option>{/each}
              </select>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
  {/each}
</div>

<style>
  .board { display: flex; align-items: stretch; gap: var(--md); min-height: 100%; }
  .board section { flex: 0 0 240px; border: 1px solid var(--border); border-radius: 12px; padding: var(--sm); }
  .gallery section + section { margin-top: var(--lg); }
  h2 { margin: 0 0 var(--sm); font: 600 14px var(--font-ui); }
  h2 span { color: var(--muted); font-weight: 500; }
  ul { display: flex; flex-direction: column; gap: var(--sm); margin: 0; padding: 0; list-style: none; }
  .gallery ul { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(200px, 100%), 1fr)); }
  li { position: relative; display: flex; flex-direction: column; align-items: flex-start; gap: var(--xs); padding: var(--sm) var(--md); border-radius: 12px; background: var(--panel); }
  .movable { cursor: grab; user-select: none; }
  .open { max-width: 100%; overflow: hidden; padding: 0; background: transparent; white-space: nowrap; text-overflow: ellipsis; font-weight: 600; }
  p { margin: 0; font-size: 12px; overflow-wrap: anywhere; }
  p span, .mark { color: var(--muted); }
  select { width: auto; max-width: 100%; }
  @media (pointer: coarse) {
    .open, select { min-height: 44px; }
  }
</style>
