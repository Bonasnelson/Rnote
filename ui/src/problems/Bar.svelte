<script lang="ts">
  import { icons } from "../theme/icons";
  import { labels, type Answer, type Bar } from "./bars";

  // Above the note, not a dialog: typing keeps working until it is answered.
  let { name, bar, onanswer }: { name: string; bar: Bar; onanswer: (answer: Answer) => void } = $props();
</script>

<div class={["bar", { failure: bar.failure }]} data-zone="problem" tabindex="-1">
  <div role="alert">
    <p class="problem">{@html icons.warning}<span><span class="said">{name}: </span>{bar.text}</span></p>
    {#if bar.hint}<p>{#each bar.hint as line (line)}<span class="line">{line}</span>{/each}</p>{/if}
  </div>
  <div class="actions">
    {#each bar.actions as answer, i (answer)}
      <button class={["action", { primary: i === 0 && !bar.plain }]} onclick={() => onanswer(answer)}>{labels[answer]}</button>
    {/each}
  </div>
</div>

<style>
  .bar { padding: var(--sm) calc(max(0px, (100% - 748px) / 2) + 64px); border-bottom: 1px solid var(--border); background: var(--panel); }
  p { margin: 0 0 var(--sm); }
  .problem { color: var(--text); }
  .problem :global(svg) { color: var(--warning); }
  .failure .problem :global(svg) { color: var(--error); }
  .line { display: block; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--sm); }
</style>
