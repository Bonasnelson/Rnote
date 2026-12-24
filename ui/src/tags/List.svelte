<!-- Every tag with its count, under the folders. Choosing one shows its notes. -->
<script lang="ts">
  import type { TagColor } from "../start/shell";
  import { glide } from "../files/glide";
  import { pop } from "../theme/motion";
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
        <li animate:glide in:pop out:pop>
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
  .tags { display: flex; flex: none; flex-direction: column; max-height: 40%; padding-top: var(--md); }
  h2 { margin-bottom: var(--xs); padding: 0 var(--sm); }
  ul { min-height: 0; margin: 0; padding: 0; overflow-y: auto; list-style: none; }
  button {
    display: flex;
    align-items: center;
    gap: var(--sm);
    width: 100%;
    height: 28px;
    padding: 0 var(--sm);
    background: transparent;
    cursor: pointer;
    text-align: left;
  }
  button:hover { background: var(--panel); }
  button:focus-visible { outline-offset: -2px; }
  .current, .current:hover { background: var(--wash); color: var(--accent); font-weight: 650; }
  /* As wide as a folder's icon, so the names line up. */
  .dot { flex: none; width: 12px; height: 12px; margin: 0 2px; border-radius: 4px; transition: background-color var(--base) ease-out; }
  .name { flex: 1; min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .count { flex: none; color: var(--muted); font-size: 12px; font-weight: 400; }
  p { margin: var(--xs) 0; padding: 0 var(--sm); color: var(--muted); font-size: 12px; }
</style>
