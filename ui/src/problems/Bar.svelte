<script lang="ts">
  import { icons } from "../theme/icons";
  import { pop } from "../theme/motion";
  import { labels, type Answer, type Bar } from "./bars";

  // Above the note, not a dialog: typing keeps working until it is answered.
  let { name, bar, onanswer }: { name: string; bar: Bar; onanswer: (answer: Answer) => void } = $props();
</script>

<div class={["bar", { failure: bar.failure }]} data-zone="problem" tabindex="-1" out:pop|global={{ from: 0.97 }}>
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
  .bar { flex: none; margin: var(--sm) var(--sm) 0; padding: var(--md) var(--lg); border-radius: var(--radius-md); background: var(--panel); animation: drop var(--slow) var(--out); }
  /* Answered: it fades over the note, which moves up at once. */
  .bar:global([inert]) { position: absolute; z-index: 1; left: 0; right: 0; }
  .action:not(.primary) { background: var(--border); }
  @keyframes drop { from { opacity: 0; transform: translateY(-12px); } }
  p { margin: 0 0 var(--sm); }
  .problem { color: var(--text); }
  .problem :global(svg) { color: var(--warning); }
  .failure .problem :global(svg) { color: var(--error); }
  .line { display: block; }
  .actions { display: flex; flex-wrap: wrap; gap: var(--sm); }
</style>
