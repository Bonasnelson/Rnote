<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import type { EngineError } from "../../contract/types/EngineError";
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
  import { createSaver } from "./save/saver";
  import type { Saved, Tab } from "./start/shell";
  import { close, cycle, move, none, open, place, type Tabs } from "./tabs/tabs";
  import Status from "./status/Status.svelte";
  import TabStrip from "./tabs/Tabs.svelte";
  import { icons } from "./theme/icons";

  let { engine, path, onready, restore, onkeep, onchoose }: {
    engine: Engine;
    path: string;
    onready: (path: string) => void;
    restore: () => Promise<Partial<Saved> | undefined>;
    onkeep: (tabs: Tab[], active: string | null) => void;
    /** Picks another folder and switches to it if `ready` says the text here is safe. */
    onchoose: (ready: () => Promise<boolean>) => void;
  } = $props();

  let library = $state.raw<Library>({ path: "", status: "reading", reason: "", entries: [] });
  // svelte-ignore state_referenced_locally
  const lib = createLibrary(engine, (state) => (library = state));
  /** Counts the saver's changes, so what is read from it is read again. */
  let saves = $state(0);
  // svelte-ignore state_referenced_locally
  const saver = createSaver(engine, { changed: () => saves++, composing: () => editor?.composing() ?? false });
  onMount(() => {
    void lib.open(path);
    return () => {
      lib.close();
      saver.close();
    };
  });

  let recorded = false;
  $effect(() => {
    if (recorded || library.status !== "ready") return;
    recorded = true;
    onready(path);
    untrack(() => void bringBack());
  });

  let layout: Layout;
  let editor = $state<Editor>();
  type Doc = { note?: Note; problem?: string; slow?: boolean; caret?: number };
  let tabs = $state.raw<Tabs>(none);
  /** What is known about each open tab. */
  let docs = $state.raw(new Map<string, Doc>());
  const active = $derived(tabs.active ? docs.get(tabs.active) : undefined);
  const reading = new Map<string, Promise<void>>();
  /** Tabs are saved only once the saved ones are back, so they are never overwritten. */
  let restored = false;
  let selected = $state("");
  let expanded = $state.raw(new Set<string>());
  let menu = $state(false);
  /** The folder a new note is offered in, while the box is open. */
  let asking = $state<string>();

  const failed = $derived.by(() => {
    void saves;
    return saver.failed();
  });
  const saveState = $derived.by(() => {
    void saves;
    return tabs.active && active?.note ? saver.state(tabs.active) : undefined;
  });

  // Leaving a tab saves its note.
  let shown: string | null = null;
  $effect(() => {
    const now = tabs.active;
    untrack(() => {
      if (shown && shown !== now) void saver.save(shown);
      shown = now;
    });
  });

  function update(at: string, doc: Doc) {
    // A tab closed while its note was read stays closed.
    if (tabs.paths.includes(at)) docs = new Map(docs).set(at, { ...docs.get(at), ...doc });
  }

  async function read(at: string) {
    update(at, { problem: undefined });
    const wait = setTimeout(() => update(at, { slow: true }), 200);
    try {
      const note = await engine.call("read_note", { path: at });
      saver.opened(at, note.version);
      update(at, { note });
    } catch (error) {
      const gone = (error as EngineError).kind === "not_found";
      update(at, { problem: gone ? `“${title(at)}” is no longer here.` : `Can't open “${title(at)}”. ${reason(error)}` });
    } finally {
      clearTimeout(wait);
      update(at, { slow: false });
      reading.delete(at);
    }
  }

  /** Reads the note of a tab, once. A failed read is tried again the next time. */
  function load(at: string) {
    if (docs.get(at)?.note) return;
    if (!reading.has(at)) reading.set(at, read(at));
    return reading.get(at);
  }

  async function openNote(at: string, focus = true) {
    layout.dismiss();
    tabs = open(tabs, at);
    await load(at);
    if (!focus || tabs.active !== at || !docs.get(at)?.note) return;
    await tick();
    editor?.focus();
  }

  async function shut(at: string) {
    // A note that cannot be written keeps its tab, so its text is not dropped.
    if (!(await saver.save(at))) return;
    const wasShown = tabs.active === at;
    tabs = close(tabs, at);
    saver.forget(at);
    editor?.forget(at);
    docs = new Map(docs);
    docs.delete(at);
    if (!wasShown) return;
    if (tabs.active) void openNote(tabs.active);
    else void tick().then(() => layout.focusZone("note"));
  }

  const step = (by: 1 | -1) => {
    const next = cycle(tabs, by).active;
    if (next) void openNote(next);
  };

  async function bringBack() {
    let saved: Partial<Saved> | undefined;
    try {
      saved = await restore();
    } catch (error) {
      // Saving stays off, so what is in the settings file is left alone.
      return console.warn(error);
    }
    const kept = saved?.tabs ?? [];
    const paths = kept.map((tab) => tab.path);
    docs = new Map([...kept.map((tab) => [tab.path, { caret: tab.cursor }] as const), ...docs]);
    // Notes opened while this was loading stay open and in front.
    tabs = {
      paths: [...paths, ...tabs.paths.filter((p) => !paths.includes(p))],
      active: tabs.active ?? saved?.active ?? paths[0] ?? null,
    };
    restored = true;
    if (tabs.active) void load(tabs.active);
  }

  function keep() {
    if (!restored) return;
    onkeep(
      tabs.paths.map((p) => ({ path: p, cursor: editor?.caretOf(p) ?? docs.get(p)?.caret ?? 0 })),
      tabs.active,
    );
  }
  $effect(() => {
    void tabs;
    untrack(keep);
  });

  function choose() {
    keep();
    onchoose(() => saver.saveAll());
  }

  function askNew() {
    if (library.status !== "ready") return;
    const at = selected || tabs.active || "";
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
    { label: "Save now", keys: "Ctrl+S", run: () => tabs.active && void saver.save(tabs.active) },
    { label: "Choose folder", keys: "Ctrl+Shift+O", run: choose },
    { label: "Next tab", keys: "Ctrl+Tab", run: () => step(1) },
    { label: "Previous tab", keys: "Ctrl+Shift+Tab", run: () => step(-1) },
    { label: "Close tab", keys: "Ctrl+W", run: () => tabs.active && shut(tabs.active) },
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

<svelte:window {onkeydown} onblur={keep} />

{#snippet strip()}
  <TabStrip
    {tabs}
    root={path}
    marked={failed}
    onopen={openNote}
    onclose={shut}
    onmove={(at, by) => (tabs = move(tabs, at, by))}
    onplace={(at, over) => (tabs = place(tabs, at, over))}
  />
{/snippet}

{#snippet page()}
  {#if active?.problem}
    <div class="page">
      <p class="problem" role="alert">{@html icons.warning}{active.problem}</p>
      <button class="action" onclick={() => shut(tabs.active!)}>Close</button>
    </div>
  {:else if active?.slow}
    <p class="empty page">Opening…</p>
  {:else if !tabs.active}
    <p class="empty page">No note open. Ctrl+P opens one, Ctrl+N writes a new one.</p>
  {/if}
  <!-- Out of sight but still laid out, so the note leaving keeps its scroll position. -->
  <div class={["open", { away: !active?.note }]}>
    <Editor
      bind:this={editor}
      path={active?.note ? tabs.active! : undefined}
      text={active?.note?.text}
      caret={active?.caret}
      onedit={saver.edited}
    />
  </div>
{/snippet}

<Layout bind:this={layout} tabs={strip} note={page}>
  {#snippet list()}
    <FileList
      {library}
      current={tabs.active ?? undefined}
      bind:selected
      bind:expanded
      onopen={openNote}
      onnew={askNew}
      onchoose={choose}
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
    <Status state={saveState} failed={failed.size} />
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
  .page { position: absolute; inset: 0 0 auto; padding: var(--lg); }
  .open { height: 100%; }
  .away { visibility: hidden; }
</style>
