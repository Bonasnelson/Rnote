<script lang="ts">
  import type { EngineError } from "../../../contract/types/EngineError";
  import type { HistoryEntry } from "../../../contract/types/HistoryEntry";
  import { onMount } from "svelte";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";

  let { engine, path, name, locked, onrestore, onclose }: {
    engine: Engine;
    path: string;
    name: string;
    /** A read-only note can be looked back on, not restored. */
    locked: boolean;
    /** Why it was not restored, or nothing once the dialog can go. */
    onrestore: (text: string) => Promise<string | undefined>;
    onclose: () => void;
  } = $props();

  const time = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });
  const size = (bytes: number) => (bytes < 1024 ? `${bytes} B` : `${(bytes / 1024).toFixed(1)} KB`);

  let copies = $state.raw<HistoryEntry[]>();
  let chosen = $state("");
  let text = $state.raw<string>();
  let problem = $state("");
  let busy = $state(false);
  let asked = 0;

  async function choose(id: string) {
    const turn = ++asked;
    chosen = id;
    text = undefined;
    problem = "";
    try {
      const found = await engine.call("read_history", { path, id });
      if (turn === asked) text = found.text;
    } catch (error) {
      if (turn !== asked) return;
      if ((error as EngineError).kind !== "not_found") return void (problem = reason(error));
      // Pruned while the list was open.
      await list();
      problem = "That copy is no longer kept.";
    }
  }

  async function list() {
    try {
      copies = await engine.call("history", { path });
      chosen = "";
      text = undefined;
    } catch (error) {
      copies = [];
      problem = reason(error);
    }
  }

  onMount(() => void list().then(() => copies?.[0] && choose(copies[0].id)));

  async function putBack(close: () => void) {
    busy = true;
    problem = (await onrestore(text!)) ?? "";
    busy = false;
    if (!problem) close();
  }
</script>

<Floating heading="History of “{name}”" large {onclose}>
  {#snippet children(close)}
    <button class="action close" onclick={close}>Close</button>
    {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
    {#if !copies}
      <p role="status">Loading…</p>
    {:else if !copies.length}
      {#if !problem}<p>Earlier versions are kept as you save.</p>{/if}
    {:else}
      <div class="body">
        <ul aria-label="Earlier versions">
          {#each copies as copy (copy.id)}
            <li>
              <button aria-current={copy.id === chosen} onclick={() => void choose(copy.id)}>
                {time.format(copy.keptAt)}<small>{size(copy.size)}</small>
              </button>
            </li>
          {/each}
        </ul>
        <!-- Focusable, so a long text scrolls from the keyboard. -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
        <pre tabindex="0" aria-label="Text of the chosen version">{text ?? (chosen ? "Loading…" : "Choose a version.")}</pre>
      </div>
      {#if !locked}
        <button class="action primary restore" disabled={busy || text === undefined} onclick={() => void putBack(close)}>Restore</button>
      {/if}
    {/if}
  {/snippet}
</Floating>

<style>
  .close { position: absolute; top: var(--md); right: var(--md); }
  p { margin: var(--md) 0 0; }
  p:not(.problem) { color: var(--muted); }
  .body { display: flex; flex: 1; gap: var(--md); min-height: 0; margin-top: var(--md); }
  ul { flex: none; width: 224px; margin: 0; padding: 0; overflow-y: auto; list-style: none; }
  li button { display: flex; justify-content: space-between; align-items: center; gap: var(--sm); width: 100%; min-height: 44px; padding: 0 var(--md); background: transparent; text-align: left; }
  li button:hover { background: var(--panel); }
  li button[aria-current="true"] { background: var(--wash); outline: 2px solid var(--accent); outline-offset: -2px; }
  small { color: var(--muted); }
  pre { flex: 1; min-width: 0; margin: 0; padding: var(--md); overflow: auto; border-radius: var(--radius-sm); background: var(--panel); font: inherit; white-space: pre-wrap; }
  .restore { align-self: flex-end; margin-top: var(--md); }
  @media (max-width: 599px) {
    .body { flex-direction: column; }
    ul { width: auto; max-height: 30%; }
  }
</style>
