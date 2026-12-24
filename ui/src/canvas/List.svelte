<!-- The folder's canvases, under the folders. Not there while there are none. -->
<script lang="ts">
  import { title } from "../files/tree";
  import { icons } from "../theme/icons";

  let { paths, current, onpick }: { paths: string[]; current: string | null; onpick: (path: string) => void } = $props();
</script>

{#if paths.length > 0}
  <div class="canvases">
    <h2>Canvases</h2>
    <ul>
      {#each paths as path (path)}
        <li>
          <button type="button" class={{ current: path === current }} aria-current={path === current} title={path} onclick={() => onpick(path)}>
            {@html icons.graph}<span>{title(path)}</span>
          </button>
        </li>
      {/each}
    </ul>
  </div>
{/if}

<style>
  .canvases { display: flex; flex: none; flex-direction: column; max-height: 30%; padding-top: var(--md); }
  h2 { margin-bottom: var(--xs); padding: 0 var(--sm); }
  ul { min-height: 0; margin: 0; padding: 0; overflow-y: auto; list-style: none; }
  button { display: flex; align-items: center; gap: var(--sm); width: 100%; height: 28px; padding: 0 var(--sm); background: transparent; cursor: pointer; text-align: left; }
  button:hover { background: var(--panel); }
  button:focus-visible { outline-offset: -2px; }
  .current, .current:hover { background: var(--wash); color: var(--accent); font-weight: 650; }
  button :global(svg) { flex: none; width: 16px; height: 16px; fill: currentColor; }
  span { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
