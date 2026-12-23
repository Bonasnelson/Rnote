<script lang="ts">
  import Floating from "../theme/Floating.svelte";
  import type { Choice, Question } from "./leave";

  let { question, onanswer }: { question: Question; onanswer: (choice: Choice) => void } = $props();

  // Esc closes the dialog without a button, and that cancels.
  let chosen: Choice = "cancel";
</script>

<Floating heading={question.heading} onclose={() => onanswer(chosen)}>
  {#snippet children(close)}
    <p>{question.body}</p>
    <div class="actions">
      {#each question.choices as choice, i (choice.id)}
        <!-- svelte-ignore a11y_autofocus (a modal dialog starts on one of its buttons) -->
        <button
          class={["action", { primary: i === 0 }]}
          autofocus={choice.id === question.focus}
          onclick={() => {
            chosen = choice.id;
            close();
          }}>{choice.label}</button
        >
      {/each}
    </div>
  {/snippet}
</Floating>

<style>
  p { margin: 0 0 var(--lg); overflow-wrap: anywhere; }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); }
</style>
