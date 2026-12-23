<script lang="ts">
  import { icons } from "../theme/icons";
  import { labels, type Answer, type Bar } from "./bars";

  // Above the note, not a dialog: typing keeps working until it is answered.
  let { name, bar, onanswer }: { name: string; bar: Bar; onanswer: (answer: Answer) => void } = $props();
</script>

<div class="bar" data-zone="problem" tabindex="-1">
  <div role="alert">
    <p class="problem">{@html icons.warning}<span><span class="said">{name}: </span>{bar.text}</span></p>
    {#if bar.hint}<p class="hint">{bar.hint}</p>{/if}
  </div>
  <div class="actions">
    {#each bar.actions as answer, i (answer)}
      <button class={["action", { primary: i === 0 }]} onclick={() => onanswer(answer)}>{labels[answer]}</button>
    {/each}
  </div>
</div>

<style>
  .bar { padding: var(--sm) var(--lg); border-bottom: 1px solid var(--border); background: var(--panel); }
  p { margin: 0 0 var(--sm); }
  .hint { color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; gap: var(--sm); }
</style>
