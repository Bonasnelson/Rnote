<!-- Marks on a PDF. The file itself is never changed: the marks are saved into a copy. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { base64 } from "../editor/picture";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import type { openPdf, Tool } from "./pdf";

  let { address, onsave, onopen, onclose }: {
    address: string;
    /** Writes the copy and gives its path in the folder. */
    onsave: (data: string) => Promise<string>;
    onopen: (path: string) => void;
    onclose: () => void;
  } = $props();

  const tools: [Tool, string][] = [["select", "Select"], ["highlight", "Highlight"], ["draw", "Draw"], ["text", "Text"]];

  let container: HTMLDivElement;
  let pdf = $state.raw<Awaited<ReturnType<typeof openPdf>>>();
  let ready = $state(false);
  let markable = $state(true);
  let tool = $state<Tool>("highlight");
  let unsaved = $state(false);
  let asking = $state(false);
  let busy = $state(false);
  let copy = $state("");
  let problem = $state("");

  function use(next: Tool) {
    tool = next;
    pdf?.use(next);
  }

  onMount(() => {
    let gone = false;
    void (async () => {
      try {
        const found = await fetch(address);
        if (!found.ok) return void (problem = "Can't open the PDF. The file is not there any more.");
        const data = await found.arrayBuffer();
        const { openPdf } = await import("./pdf");
        if (gone) return;
        const opened = await openPdf(
          data,
          container,
          (can) => {
            ready = true;
            markable = can;
            if (can) use(tool);
          },
          () => (unsaved = true),
        );
        if (gone) opened.close();
        else pdf = opened;
      } catch (error) {
        problem =
          error instanceof Error && error.name === "PasswordException"
            ? "Can't open the PDF. It needs a password."
            : "Can't open the PDF. It may be damaged.";
      }
    })();
    return () => {
      gone = true;
      pdf?.close();
    };
  });

  async function save() {
    busy = true;
    problem = copy = "";
    try {
      const bytes = await pdf!.bytes();
      unsaved = false;
      copy = await onsave(await base64(new Blob([bytes as Uint8Array<ArrayBuffer>])));
    } catch (error) {
      unsaved = true;
      problem = `Can't save the copy. ${reason(error)}`;
    }
    busy = false;
  }

  /** Closes, after asking when marks would be lost. */
  function leave(close: () => void) {
    pdf?.commit();
    if (unsaved) asking = true;
    else close();
  }

  // pdf.js takes Escape for itself in some tools, so the dialog is closed from here.
  function onkeydown(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    // In a text box, Escape only ends the typing.
    if ((event.target as HTMLElement).isContentEditable) return;
    pdf?.commit();
    if (unsaved) asking = !asking;
    else container.closest("dialog")!.close();
  }
</script>

<svelte:window onkeydowncapture={onkeydown} />

<Floating heading="Annotate PDF" large {onclose}>
  {#snippet children(close)}
    <div class="body">
      <div class="row" role="toolbar" aria-label="Marks">
        {#each tools as [name, label] (name)}
          <button class="action" aria-pressed={tool === name} disabled={!ready || !markable} onclick={() => use(name)}>{label}</button>
        {/each}
        <span class="gap"></span>
        <button class="action" aria-label="Zoom out" disabled={!ready} onclick={() => pdf?.smaller()}>−</button>
        <button class="action" aria-label="Zoom in" disabled={!ready} onclick={() => pdf?.bigger()}>+</button>
      </div>
      <div class="pages">
        <div class="scroll" bind:this={container}><div class="pdfViewer"></div></div>
        {#if !ready && !problem}<p class="opening" role="status">Opening…</p>{/if}
      </div>
      {#if !markable}<p role="status">This PDF does not allow marks.</p>{/if}
      {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
      <div class="row">
        {#if asking}
          <p role="alert">Close without saving the marks?</p>
          <span class="gap"></span>
          <button class="action" onclick={() => (asking = false)} {@attach (button) => (button as HTMLButtonElement).focus()}>Keep editing</button>
          <button class="action" onclick={close}>Discard</button>
        {:else}
          <p role="status">{copy && `Saved as ${copy}`}</p>
          {#if copy && !unsaved}<button class="action" onclick={() => onopen(copy)}>Open copy</button>{/if}
          <span class="gap"></span>
          <button class="action" disabled={busy} onclick={() => leave(close)}>Close</button>
          <button class="action primary" disabled={busy || !ready || !markable} onclick={() => void save()}>Save copy</button>
        {/if}
      </div>
    </div>
  {/snippet}
</Floating>

<style>
  .body { display: flex; flex: 1; flex-direction: column; gap: var(--sm); min-height: 0; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); }
  .row p, .body > p { margin: 0; overflow-wrap: anywhere; }
  .gap { flex: 1; }
  [aria-pressed="true"] { box-shadow: inset 0 0 0 2px var(--accent); }
  .pages { position: relative; flex: 1; min-height: 0; overflow: hidden; border-radius: var(--radius); background: var(--panel); }
  /* pdf.js asks for an absolutely placed box that scrolls. */
  .scroll { position: absolute; inset: 0; overflow: auto; }
  .opening { position: absolute; inset: 0; margin: 0; display: grid; place-content: center; color: var(--muted); }
  @media (pointer: coarse) {
    button { min-height: 44px; }
  }
</style>
