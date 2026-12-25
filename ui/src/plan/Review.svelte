<!-- The last 7 days: what was done, what is open, which notes changed. -->
<script lang="ts">
  import { onMount } from "svelte";
  import Events from "../calendar/Events.svelte";
  import { plain, type Placed } from "../calendar/logic";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { today } from "../views/logic";
  import { addDays, makeNote, ready, review, reviewText, type Review } from "./logic";
  import "./plan.css";

  let { engine, onopen, onclose }: { engine: Engine; onopen: (path: string) => void; onclose: () => void } = $props();

  const day = today();
  const saved = `Reviews/${day}.md`;
  let found = $state.raw<Review>();
  let problem = $state("");
  let existed = $state(false);
  let saving = false;
  let events: Placed[] = [];

  const name = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");

  async function read() {
    problem = "";
    try {
      const [tasks, entries, tags] = await Promise.all([
        ready(() => engine.call("tasks", {})),
        engine.call("list_entries", {}),
        ready(() => engine.call("note_tags", {})),
      ]);
      found = review(tasks, entries, tags, day);
    } catch (error) {
      problem = `Can't make the review. ${reason(error)}`;
    }
  }
  onMount(() => void read());

  async function save(close: () => void) {
    if (saving || !found) return;
    saving = true;
    problem = "";
    try {
      if (await makeNote(engine, saved, reviewText(day, found, events.map((one) => `- ${one.day} ${plain(one.event.title)}`)))) {
        close();
        onopen(saved);
      } else existed = true;
    } catch (error) {
      problem = `Not saved. ${reason(error)}`;
    }
    saving = false;
  }
</script>

<Floating heading="Weekly review" large {onclose}>
  {#snippet children(close)}
    <div class="plan">
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      <div class="rows">
        <Events {engine} from={addDays(day, -6)} to={day} onopen={(path) => (close(), onopen(path))} onfound={(found) => (events = found)} />
        {#if found}
          {#each [["Done", found.done], ["Open", found.open]] as const as [heading, tasks] (heading)}
            <h3>{heading} ({tasks.length})</h3>
            <ul>
              {#each tasks.slice(0, 100) as task (`${task.path}:${task.line}`)}
                <li><button class="open" onclick={() => (close(), onopen(task.path))}>{task.text} <small>{name(task.path)}{task.due && !task.done ? `, due ${task.due}` : ""}</small></button></li>
              {:else}
                <li class="none">Nothing.</li>
              {/each}
            </ul>
          {/each}
          {#each [["Changed notes", found.changed], ["Important", found.important]] as const as [heading, paths] (heading)}
            <h3>{heading} ({paths.length})</h3>
            <ul>
              {#each paths.slice(0, 100) as path (path)}
                <li><button class="open" onclick={() => (close(), onopen(path))}>{name(path)}</button></li>
              {:else}
                <li class="none">{heading === "Important" ? "No note is tagged “important”." : "Nothing."}</li>
              {/each}
            </ul>
          {/each}
        {:else if !problem}
          <p class="none" role="status">Reading the folder…</p>
        {/if}
      </div>
      {#if existed}<p role="status">A review for today is already saved. It was not changed.</p>{/if}
      <div class="actions">
        {#if problem && !found}<button class="action" onclick={() => void read()}>Try again</button>{/if}
        {#if existed}<button class="action" onclick={() => (close(), onopen(saved))}>Open it</button>{/if}
        <button class="action primary" disabled={!found || existed} onclick={() => void save(close)}>Save as note</button>
        <button class="action" onclick={close}>Close</button>
      </div>
    </div>
  {/snippet}
</Floating>
