<!-- The notes of type "book", by how far they are read. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { QueryResult } from "../../../contract/types/QueryResult";
  import type { Record } from "../../../contract/types/Record";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { today } from "../views/logic";
  import NewRecord from "../views/NewRecord.svelte";
  import { ready } from "./logic";
  import "./plan.css";

  let { engine, onset, onopen, onclose }: {
    engine: Engine;
    /** Null when written, else why not. */
    onset: (path: string, property: string, value: string) => Promise<string | null>;
    onopen: (path: string) => void;
    onclose: () => void;
  } = $props();

  const stages = ["to read", "reading", "done"];
  let found = $state.raw<QueryResult>();
  let problem = $state("");
  let adding = $state(false);

  const name = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");
  const value = (book: Record, property: string) => book.values.find((one) => one.name === property)?.value ?? "";
  const stage = (book: Record) => (stages.includes(value(book, "status")) ? value(book, "status") : "to read");

  async function read() {
    try {
      found = await ready(() => engine.call("query", { query: { note_type: "book", filter: null, sort: [], group: null }, today: today() }));
    } catch (error) {
      problem = `Can't read the books. ${reason(error)}`;
    }
  }
  onMount(() => void read());

  async function move(book: Record, to: string) {
    problem = "";
    const failed = await onset(book.path, "status", to);
    await read();
    if (failed) problem = failed;
  }
</script>

<Floating heading="Reading list" large {onclose}>
  {#snippet children(close)}
    <div class="plan">
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      <div class="rows">
        {#if found}
          {#each stages as group (group)}
            {const books = $derived(found!.rows.filter((book) => stage(book) === group))}
            <h3>{group[0]!.toUpperCase() + group.slice(1)} ({books.length})</h3>
            <ul>
              {#each books as book (book.path)}
                <li>
                  <button class="open" onclick={() => (close(), onopen(book.path))}>{name(book.path)} <small>{value(book, "author")}</small></button>
                  <select aria-label={`Status of ${name(book.path)}`} value={group} onchange={(event) => void move(book, event.currentTarget.value)}>
                    {#each stages as one (one)}<option value={one}>{one}</option>{/each}
                  </select>
                </li>
              {:else}
                <li class="none">None.</li>
              {/each}
            </ul>
          {/each}
        {:else if !problem}
          <p class="none" role="status">Reading the books…</p>
        {/if}
      </div>
      <div class="actions">
        <button class="action primary" disabled={!found} onclick={() => (adding = true)}>Add book</button>
        <button class="action" onclick={close}>Close</button>
      </div>
    </div>
  {/snippet}
</Floating>
{#if adding && found}
  <NewRecord {engine} kind={found.note_type} onadded={() => void read()} onclose={() => (adding = false)} />
{/if}
