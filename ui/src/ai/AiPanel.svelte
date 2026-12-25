<!-- One answer of the model. Nothing in a note changes until it is accepted here. -->
<script lang="ts" module>
  export type Job =
    | { kind: "edit"; action: "summarise" | "rewrite"; text: string; accept: (text: string, how: "replace" | "below") => boolean }
    | { kind: "suggest"; path: string; text: string; link: (target: string) => boolean; tag: (tag: string) => boolean }
    | { kind: "ask"; open: (path: string) => void };
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import type { AiAnswer } from "../../../contract/types/AiAnswer";
  import type { AiSuggestions } from "../../../contract/types/AiSuggestions";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";

  let { engine, job, onclose }: { engine: Engine; job: Job; onclose: () => void } = $props();

  let busy = $state(false);
  let problem = $state("");
  let written = $state<string>();
  let found = $state.raw<AiSuggestions>();
  let answer = $state.raw<AiAnswer>();
  let question = $state("");
  let added = $state<string[]>([]);

  // A panel closed meanwhile is gone, so a late answer goes nowhere.
  async function run(call: () => Promise<void>) {
    busy = true;
    problem = "";
    try {
      await call();
    } catch (error) {
      problem = reason(error);
    }
    busy = false;
  }
  onMount(() => {
    if (job.kind === "edit") {
      const { action, text } = job;
      if (!text.trim()) problem = "Select some text first.";
      else void run(async () => void (written = (await engine.call("ai_edit", { action, text })).text));
    } else if (job.kind === "suggest") {
      const { path, text } = job;
      void run(async () => void (found = await engine.call("ai_suggest", { path, text })));
    }
  });
  function ask(event: SubmitEvent) {
    event.preventDefault();
    if (question.trim() && !busy) void run(async () => void (answer = await engine.call("ai_ask", { question })));
  }
  function accept(how: "replace" | "below", close: () => void) {
    if (job.kind !== "edit" || written === undefined) return;
    if (job.accept(written, how)) close();
    else problem = "The note changed while waiting, so nothing was replaced.";
  }
  function add(item: string, done: boolean) {
    if (done) added.push(item);
    else problem = "This could not be added to the note.";
  }
  const heading = $derived(job.kind === "ask" ? "Ask my notes" : job.kind === "suggest" ? "Links and tags" : job.action === "summarise" ? "Summary" : "Rewrite");
</script>

<Floating {heading} large={job.kind !== "suggest"} {onclose}>
  {#snippet children(close)}
    <div class="body">
      {#if job.kind === "edit" && job.text.trim()}
        <div class="sides">
          <section><h3>Selected</h3><p class="text">{job.text}</p></section>
          {#if written !== undefined}<section><h3>Suggested</h3><p class="text">{written}</p></section>{/if}
        </div>
      {:else if job.kind === "suggest" && found}
        {#if !found.links.length && !found.tags.length}<p class="note">There is nothing to suggest for this note.</p>{/if}
        <ul>
          {#each found.links as target (target)}
            {const item = $derived(`[[${target}]]`)}
            <li><span>{item}</span><button class="action" disabled={added.includes(item)} onclick={() => job.kind === "suggest" && add(item, job.link(target))}>{added.includes(item) ? "Added" : "Add link"}</button></li>
          {/each}
          {#each found.tags as tag (tag)}
            {const item = $derived(`#${tag}`)}
            <li><span>{item}</span><button class="action" disabled={added.includes(item)} onclick={() => job.kind === "suggest" && add(item, job.tag(tag))}>{added.includes(item) ? "Added" : "Add tag"}</button></li>
          {/each}
        </ul>
        {#if found.links.length}<p class="note">A link is added at the end of the note.</p>{/if}
      {:else if job.kind === "ask"}
        <form onsubmit={ask}>
          <!-- svelte-ignore a11y_autofocus (a modal dialog starts in its one field) -->
          <textarea aria-label="Question" rows="3" maxlength="2000" autofocus bind:value={question}></textarea>
          <button class="action primary" disabled={busy || !question.trim()}>Ask</button>
        </form>
        {#if answer}
          <!-- Plain text, so no address in it is ever loaded. -->
          <p class="text">{answer.answer}</p>
          {#if answer.sources.length}
            <h3>Notes used</h3>
            <ul>
              {#each answer.sources as path (path)}
                <li><button class="source" onclick={() => { close(); if (job.kind === "ask") job.open(path); }}>{path}</button></li>
              {/each}
            </ul>
          {/if}
        {/if}
      {/if}
      {#if busy}<p class="note" role="status">Working… this can take a few minutes. You can close this.</p>{/if}
      {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
    </div>
    <div class="actions">
      {#if job.kind === "edit" && written !== undefined}
        {#if job.action === "summarise"}<button class="action" onclick={() => accept("below", close)}>Add below</button>{/if}
        <button class="action primary" onclick={() => accept("replace", close)}>Replace</button>
      {/if}
      <button class="action" onclick={close}>Close</button>
    </div>
  {/snippet}
</Floating>

<style>
  .body { flex: 1; min-height: 0; overflow-y: auto; padding: 2px; }
  .sides { display: flex; flex-wrap: wrap; gap: var(--md); }
  section { flex: 1; min-width: 240px; }
  h3 { margin: var(--md) 0 var(--sm); font-size: 14px; font-weight: 650; }
  .text { margin: var(--sm) 0; white-space: pre-wrap; overflow-wrap: anywhere; font-family: var(--font-note); }
  .note { margin: var(--sm) 0; color: var(--muted); }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; justify-content: space-between; gap: var(--sm); margin: var(--xs) 0; overflow-wrap: anywhere; }
  form { display: flex; flex-direction: column; align-items: flex-end; gap: var(--sm); }
  textarea { width: 100%; padding: var(--sm) 12px; border: 1px solid var(--edge); border-radius: var(--radius-sm); background: var(--panel); color: var(--text); font: inherit; resize: vertical; }
  .source { background: transparent; text-align: left; text-decoration: underline; }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sm); margin-top: auto; padding-top: var(--md); }
  @media (pointer: coarse) {
    button { min-height: 44px; }
  }
</style>
