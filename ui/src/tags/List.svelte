<!-- Every tag with its count, under the folders. Choosing one shows its notes. -->
<script lang="ts">
  import type { TagColor } from "../start/shell";
  import { colorOf, type Tally } from "./tally";

  let { tags, colors, chosen, skipped, onpick }: {
    tags: Tally[];
    colors: Record<string, TagColor>;
    chosen: string;
    /** Notes that are only online, whose tags are not read. */
    skipped: number;
    onpick: (key: string) => void;
  } = $props();
</script>

{#if tags.length > 0}
  <div class="tags">
    <h2>Tags</h2>
    <ul>
      {#each tags as tag (tag.key)}
        <li>
          <button type="button" class={{ current: tag.key === chosen }} aria-current={tag.key === chosen} title={tag.name} onclick={() => onpick(tag.key)}>
            <span class="dot" style="background: var(--tag-{colorOf(colors, tag.key)})"></span>
            <span class="name">{tag.name}</span>
            <span class="count">{tag.count}</span>
          </button>
        </li>
      {/each}
    </ul>
    {#if skipped > 0}<p>{skipped} {skipped === 1 ? "note" : "notes"} not checked (online only)</p>{/if}
  </div>
{/if}

<style>
  .tags { display: flex; flex: none; flex-direction: column; max-height: 40%; padding: var(--sm) var(--sm) 0; border-top: 1px solid var(--border); }
  h2 { padding: 0 var(--sm); }
  ul { min-height: 0; margin: 0; padding: 2px; overflow-y: auto; list-style: none; }
  button {
    display: flex;
    align-items: center;
    gap: var(--sm);
    width: 100%;
    height: 28px;
    border-color: transparent;
    text-align: left;
  }
  button:focus-visible { outline-offset: -2px; }
  .current, .current:hover { background: var(--wash); color: var(--accent); font-weight: 650; }
  .dot { flex: none; width: 8px; height: 8px; border-radius: 50%; }
  .name { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .count { flex: none; color: var(--muted); font-size: 12px; font-weight: 400; }
  p { margin: var(--xs) 0; padding: 0 var(--sm); color: var(--muted); font-size: 12px; }
</style>
