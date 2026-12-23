<script lang="ts">
  import { onMount, tick } from "svelte";
  import type { Note } from "../../contract/types/Note";
  import Editor from "./editor/Editor.svelte";
  import type { Engine } from "./engine/engine";
  import FileList from "./files/FileList.svelte";
  import { createLibrary, type Library } from "./files/library";
  import NewNote from "./files/NewNote.svelte";
  import { reason } from "./files/problems";
  import { title } from "./files/tree";
  import { chord } from "./keys";
  import Layout from "./layout/Layout.svelte";
  import Menu, { type Command } from "./menu/Menu.svelte";
  import { icons } from "./theme/icons";

  let { engine, path, onready, onchoose }: {
    engine: Engine;
    path: string;
    onready: (path: string) => void;
    onchoose: () => void;
  } = $props();

  let library = $state.raw<Library>({ path: "", status: "reading", reason: "", entries: [] });
  // svelte-ignore state_referenced_locally
  const lib = createLibrary(engine, (state) => (library = state));
  onMount(() => {
    void lib.open(path);
    return lib.close;
  });

  let recorded = false;
  $effect(() => {
    if (recorded || library.status !== "ready") return;
    recorded = true;
    onready(path);
  });

  let layout: Layout;
  let editor = $state<Editor>();
  let note = $state.raw<Note>();
  let slow = $state(false);
  let failed = $state("");
  let selected = $state("");
  let expanded = $state.raw(new Set<string>());
  let menu = $state(false);
  /** The folder a new note is offered in, while the box is open. */
  let asking = $state<string>();
  let asked = 0;

  async function openNote(at: string) {
    const mine = ++asked;
    failed = "";
    layout.dismiss();
    const wait = setTimeout(() => (slow = mine === asked), 200);
    try {
      const read = await engine.call("read_note", { path: at });
      if (mine !== asked) return;
      note = read;
      slow = false;
      await tick();
      editor?.focus();
    } catch (error) {
      if (mine === asked) failed = `Can't open “${title(at)}”. ${reason(error)}`;
    } finally {
      clearTimeout(wait);
      if (mine === asked) slow = false;
    }
  }

  function askNew() {
    if (library.status !== "ready") return;
    const at = selected || note?.path || "";
    const isFolder = library.entries.some((e) => e.path === at && e.kind === "folder");
    asking = isFolder ? at : at.slice(0, Math.max(at.lastIndexOf("/"), 0));
  }

  async function create(at: string) {
    await engine.call("create_note", { path: at, text: null });
    await lib.refresh();
  }

  function created(at: string) {
    const parts = at.split("/");
    expanded = new Set([...expanded, ...parts.slice(1).map((_, i) => parts.slice(0, i + 1).join("/"))]);
    selected = at;
    void openNote(at);
  }

  const commands: Command[] = [
    { label: "New note", keys: "Ctrl+N", run: askNew },
    { label: "Choose folder", keys: "Ctrl+Shift+O", run: () => onchoose() },
    { label: "File list", keys: "Ctrl+Shift+E", run: () => layout.show("list") },
    { label: "Links and graph", keys: "Ctrl+Shift+M", run: () => layout.show("margin") },
    { label: "Zoom in", keys: "Ctrl+plus", run: () => editor?.zoomBy("in") },
    { label: "Zoom out", keys: "Ctrl+minus", run: () => editor?.zoomBy("out") },
    { label: "Normal size", keys: "Ctrl+0", run: () => editor?.zoomBy("reset") },
  ];

  function onkeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || (event.target as Element).closest?.("dialog")) return;
    const pressed = chord(event);
    // The editor handles its own zoom keys.
    const found = commands.find((command) => command.keys === pressed && !pressed.endsWith("+0"));
    if (!found) return;
    event.preventDefault();
    found.run();
  }
</script>

<svelte:window {onkeydown} />

{#snippet page()}
  {#if slow}
    <p class="empty page">Opening…</p>
  {:else if failed}
    <p class="problem page" role="alert">{@html icons.warning}{failed}</p>
  {:else if !note}
    <p class="empty page">No note open. Ctrl+P opens one, Ctrl+N writes a new one.</p>
  {/if}
  {#if note}
    <div class="open" hidden={slow || !!failed}>
      <Editor bind:this={editor} path={note.path} text={note.text} />
    </div>
  {/if}
{/snippet}

<Layout bind:this={layout} note={page}>
  {#snippet list()}
    <FileList
      {library}
      current={note?.path}
      bind:selected
      bind:expanded
      onopen={openNote}
      onnew={askNew}
      {onchoose}
      onretry={() => lib.open(path)}
    />
  {/snippet}
  {#snippet margin()}
    <section>
      <h2>Links here</h2>
      <p class="empty">Links not counted yet.</p>
    </section>
    <section>
      <h2>Links from this note</h2>
      <p class="empty">Links not counted yet.</p>
    </section>
  {/snippet}
  {#snippet status()}
    <button aria-haspopup="dialog" onclick={() => (menu = true)}>Menu</button>
  {/snippet}
</Layout>

{#if menu}
  <Menu {commands} onclose={() => (menu = false)} />
{/if}
{#if asking !== undefined}
  <NewNote
    folders={library.entries.filter((e) => e.kind === "folder").map((e) => e.path)}
    folder={asking}
    {create}
    oncreated={created}
    onclose={() => (asking = undefined)}
  />
{/if}

<style>
  .empty { margin: 0 0 var(--lg); color: var(--muted); }
  .page { padding: var(--lg); }
  .open { height: 100%; }
  .open[hidden] { display: none; }
</style>
