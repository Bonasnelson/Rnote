<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import type { EngineError } from "../../contract/types/EngineError";
  import type { Note } from "../../contract/types/Note";
  import type { Recovered } from "../../contract/types/Recovered";
  import Ask from "./dialogs/Ask.svelte";
  import { letGo, type Choice, type Question } from "./dialogs/leave";
  import Editor from "./editor/Editor.svelte";
  import Toolbar from "./editor/Toolbar.svelte";
  import type { Engine } from "./engine/engine";
  import FileList from "./files/FileList.svelte";
  import { createLibrary, emptyPage, type Library } from "./files/library";
  import NewNote from "./files/NewNote.svelte";
  import { reason } from "./files/problems";
  import { title } from "./files/tree";
  import { chord } from "./keys";
  import Layout from "./layout/Layout.svelte";
  import Menu, { type Command } from "./menu/Menu.svelte";
  import Bar from "./problems/Bar.svelte";
  import { bar, theirsBar, type Answer } from "./problems/bars";
  import { createSaver } from "./save/saver";
  import Settings from "./settings/Settings.svelte";
  import type { Look, Saved, Tab } from "./start/shell";
  import { close, cycle, isTheirs, move, none, open, place, realPath, theirs, type Tabs } from "./tabs/tabs";
  import Status from "./status/Status.svelte";
  import TabStrip from "./tabs/Tabs.svelte";
  import { icons } from "./theme/icons";

  let { engine, path, onready, restore, onkeep, onchoose, look, onlook }: {
    engine: Engine;
    path: string;
    onready: (path: string) => void;
    restore: () => Promise<Partial<Saved> | undefined>;
    onkeep: (tabs: Tab[], active: string | null) => Promise<void>;
    /** Picks another folder and switches to it if `ready` says the text here is safe. */
    onchoose: (ready: () => Promise<boolean>) => void;
    look: Look;
    onlook: (look: Look) => void;
  } = $props();

  let library = $state.raw<Library>({ path: "", status: "reading", reason: "", entries: [] });
  // svelte-ignore state_referenced_locally
  const lib = createLibrary(engine, (state) => (library = state));
  /** Counts the saver's changes, so what is read from it is read again. */
  let saves = $state(0);
  // svelte-ignore state_referenced_locally
  const saver = createSaver(engine, {
    changed: () => saves++,
    composing: () => editor?.composing() ?? false,
    reloaded(at, note) {
      update(at, { note: { ...note, path: at } });
      editor?.reload(at, note.text, !!note.readOnly);
    },
    created: () => void lib.refresh(),
  });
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
    // With the file list closed nothing has taken the focus the start screen held.
    void tick().then(() => document.activeElement === document.body && layout.focusZone("note"));
  });

  let layout: Layout;
  let editor = $state<Editor>();
  type Doc = { note?: Note; problem?: string; slow?: boolean; caret?: number };
  let tabs = $state.raw<Tabs>(none);
  /** What is known about each open tab. */
  let docs = $state.raw(new Map<string, Doc>());
  const active = $derived(tabs.active ? docs.get(tabs.active) : undefined);
  /** The note on screen can be read but not changed. */
  const locked = $derived(!!active?.note?.readOnly || (!!tabs.active && isTheirs(tabs.active)));
  const reading = new Map<string, Promise<void>>();
  /** Recovery copies from before, until their note's tab has read them. */
  const copies = new Map<string, Recovered>();
  /** Tabs are saved only once the saved ones are back, so they are never overwritten. */
  let restored = false;
  let selected = $state("");
  let expanded = $state.raw(new Set<string>());
  /** The button the menu opened from, while it is open. */
  let menu = $state.raw<HTMLElement>();
  let settings = $state(false);
  /** The folder a new note is offered in, while the box is open. */
  let asking = $state<string>();

  const failed = $derived.by(() => {
    void saves;
    return saver.failed();
  });
  const saveState = $derived.by(() => {
    void saves;
    return tabs.active && active?.note && !isTheirs(tabs.active) ? saver.state(tabs.active) : undefined;
  });
  const problem = $derived.by(() => {
    void saves;
    if (!tabs.active || !active?.note) return;
    return isTheirs(tabs.active) ? theirsBar(title(realPath(tabs.active))) : bar(saver.problem(tabs.active));
  });
  const empty = $derived(emptyPage(library));
  const lost = $derived(library.status === "lost");
  const failedFolder = $derived(lost || library.status === "unreadable");

  // Coming from the start screen, focus would be nowhere.
  const claim = (element: HTMLElement) =>
    untrack(() => {
      if (document.activeElement === document.body) element.focus();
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
    const file = realPath(at);
    try {
      let note = await engine.call("read_note", { path: file });
      // A tab closed while its note was read leaves nothing behind.
      if (!tabs.paths.includes(at)) return;
      if (!isTheirs(at)) {
        saver.opened({ ...note, path: at });
        const copy = copies.get(at);
        if (copy) {
          copies.delete(at);
          saver.restore(copy, note);
          note = { ...note, text: saver.text(at) };
        }
      }
      update(at, { note });
    } catch (error) {
      const gone = (error as EngineError).kind === "not_found";
      const copy = gone ? copies.get(at) : undefined;
      if (copy && tabs.paths.includes(at)) {
        copies.delete(at);
        saver.restore(copy);
        update(at, { note: { path: at, text: copy.text, version: copy.baseVersion, readOnly: null } });
      } else {
        const name = title(file);
        update(at, { problem: gone ? `“${name}” is no longer here.` : `Can't open “${name}”. ${reason(error)}` });
      }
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

  let question = $state.raw<{ asked: Question; answer: (choice: Choice) => void }>();
  /** One question at a time; anything else asking meanwhile is told no. */
  function ask(asked: Question) {
    if (question) return Promise.resolve<Choice>("cancel");
    return new Promise<Choice>((answer) => (question = { asked, answer }));
  }
  function answered(choice: Choice) {
    const { answer } = question!;
    question = undefined;
    answer(choice);
  }

  const copyText = (text: string) => navigator.clipboard.writeText(text).catch((error) => console.warn(error));

  /** The note now lives in another file: its tab follows, with its undo history. */
  function moved(from: string, to: string) {
    const doc = docs.get(from);
    // A locked editor is built again, since the copy can be written.
    if (doc?.note?.readOnly) editor?.forget(from);
    else editor?.rename(from, to);
    docs = new Map(docs);
    docs.delete(from);
    if (doc?.note) docs.set(to, { note: { ...doc.note, path: to, text: saver.text(to), readOnly: null } });
    const renamed = (p: string) => (p === from ? to : p);
    tabs = { paths: tabs.paths.map(renamed), active: tabs.active && renamed(tabs.active) };
    void lib.refresh();
  }

  /** The tab's path once nothing of its note can be lost, or null to keep it. */
  const release = (at: string) => letGo(saver, at, { ask, moved, copy: copyText });

  async function shut(tab: string) {
    const at = await release(tab);
    if (at === null || !tabs.paths.includes(at)) return;
    const wasShown = tabs.active === at;
    tabs = close(tabs, at);
    saver.drop(at);
    copies.delete(at);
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

  /** Text from before that was never saved opens a tab of its own. */
  async function recover() {
    try {
      for (const copy of await engine.call("list_recovery", {})) {
        if (docs.get(copy.path)?.note) continue;
        copies.set(copy.path, copy);
        tabs = { paths: open(tabs, copy.path).paths, active: tabs.active ?? copy.path };
        void load(copy.path);
      }
    } catch (error) {
      console.warn(error);
    }
  }

  async function bringBack() {
    let saved: Partial<Saved> | undefined;
    try {
      saved = await restore();
    } catch (error) {
      // Saving stays off, so what is in the settings file is left alone.
      console.warn(error);
      return recover();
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
    await recover();
    if (tabs.active) void load(tabs.active);
  }

  function keep() {
    if (!restored) return;
    return onkeep(
      tabs.paths
        .filter((p) => !isTheirs(p))
        .map((p) => ({ path: p, cursor: editor?.caretOf(p) ?? docs.get(p)?.caret ?? 0 })),
      tabs.active && realPath(tabs.active),
    );
  }
  $effect(() => {
    void tabs;
    untrack(() => void keep());
  });

  let leaving: Promise<boolean> | undefined;
  /** Before the folder or the window goes: true once no note's text can be lost. */
  export function leave() {
    return (leaving ??= (async () => {
      await keep();
      // The note on screen last, so nothing typed meanwhile is left behind.
      const last = tabs.active;
      for (const at of [...tabs.paths.filter((p) => p !== last), ...(last ? [last] : [])]) {
        if ((await release(at)) !== null) continue;
        if (tabs.paths.includes(at)) void openNote(at, false);
        return false;
      }
      return true;
    })().finally(() => (leaving = undefined)));
  }

  function choose() {
    void keep();
    onchoose(leave);
  }

  let answering = false;
  async function answer(choice: Answer) {
    const at = tabs.active;
    if (!at || answering) return;
    answering = true;
    try {
      switch (choice) {
        case "retry":
          await saver.save(at);
          break;
        case "save_copy":
        case "retry_copy":
        case "keep_both": {
          const to = await saver.saveCopy(at);
          if (to) moved(at, to);
          break;
        }
        case "copy_all":
          await copyText(saver.text(at));
          break;
        case "dismiss":
          saver.dismiss(at);
          break;
        case "keep_mine":
        case "keep_restored":
          await saver.keepMine(at);
          break;
        case "use_theirs":
        case "use_saved":
          await saver.useTheirs(at, (text) => {
            if (tabs.active === at) return editor?.replace(text);
            // The person moved on while the file was read.
            editor?.forget(at);
            const note = docs.get(at)?.note;
            if (note) update(at, { note: { ...note, text } });
          });
          break;
        case "view_theirs": {
          const view = theirs(at);
          // Read again: the file may have changed since this was last looked at.
          editor?.forget(view);
          docs = new Map(docs);
          docs.delete(view);
          return void openNote(view);
        }
        case "save_again":
          await saver.saveAgain(at);
          break;
        case "folder_retry":
          await lib.open(path);
          break;
        case "folder_choose":
          return choose();
        case "close":
          return void shut(at);
        case "back":
          return void openNote(realPath(at));
      }
      await tick();
      editor?.focus();
    } finally {
      answering = false;
    }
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
    // With no note on screen the view still holds the last one, out of sight.
    { label: "Undo", gap: true, keys: "Ctrl+Z", run: () => active?.note && editor?.undoEdit() },
    { label: "Redo", keys: "Ctrl+Y", run: () => active?.note && editor?.redoEdit() },
    { label: "Bold", gap: true, keys: "Ctrl+B", run: () => active?.note && editor?.format("bold") },
    { label: "Italic", keys: "Ctrl+I", run: () => active?.note && editor?.format("italic") },
    { label: "Link", keys: "Ctrl+K", run: () => active?.note && editor?.format("link") },
    { label: "Next tab", gap: true, keys: "Ctrl+Tab", run: () => step(1) },
    { label: "Previous tab", keys: "Ctrl+Shift+Tab", run: () => step(-1) },
    { label: "Close tab", keys: "Ctrl+W", run: () => tabs.active && shut(tabs.active) },
    { label: "File list", gap: true, keys: "Ctrl+Shift+E", run: () => layout.show("list") },
    { label: "Next area", keys: "F6", run: () => layout.cycle(1) },
    { label: "Previous area", keys: "Shift+F6", run: () => layout.cycle(-1) },
    { label: "Zoom in", gap: true, keys: "Ctrl+plus", run: () => editor?.zoomBy("in") },
    { label: "Zoom out", keys: "Ctrl+minus", run: () => editor?.zoomBy("out") },
    { label: "Normal size", keys: "Ctrl+0", run: () => editor?.zoomBy("reset") },
    { label: "Settings", gap: true, keys: "Ctrl+,", run: () => (settings = true) },
  ];

  /** The editor handles these itself, and only while it has the focus. */
  const editorKeys = ["Ctrl+0", "Ctrl+Z", "Ctrl+Y", "Ctrl+B", "Ctrl+I", "Ctrl+K"];

  function onkeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || (event.target as Element).closest?.("dialog")) return;
    const pressed = chord(event);
    const found = commands.find((command) => command.keys === pressed && !editorKeys.includes(pressed));
    if (!found) return;
    event.preventDefault();
    found.run();
  }
</script>

<svelte:window
  {onkeydown}
  onblur={() => void keep()}
  onfocus={() => void engine.call("rescan", {}).catch(() => {})}
/>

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
  <!-- A lost folder comes before a note that could not be read: that is why it could not. -->
  {#if !active?.note && empty && (lost || !tabs.active)}
    <div class="page">
      {#if failedFolder}
        <p class="problem" role="alert">{@html icons.warning}{empty.text}</p>
      {:else}
        <p class="empty">{empty.text}</p>
      {/if}
      <div class="buttons">
        {#if empty.fix === "new"}
          <button class="action primary" onclick={askNew}>New note</button>
        {:else if empty.fix === "choose"}
          <button class="action primary" {@attach claim} onclick={choose}>Choose another</button>
        {:else if empty.fix === "retry"}
          <button class="action primary" {@attach claim} onclick={() => lib.open(path)}>Try again</button>
          <button class="action" onclick={choose}>Choose another</button>
        {/if}
      </div>
    </div>
  {:else if active?.problem}
    <div class="page">
      <p class="problem" role="alert">{@html icons.warning}{active.problem}</p>
      <button class="action" onclick={() => shut(tabs.active!)}>Close</button>
    </div>
  {:else if active?.slow}
    <p class="empty page">Opening…</p>
  {/if}
  <div class="column">
    {#if active?.note}
      <Toolbar {locked} onformat={(what) => editor?.format(what)} />
    {/if}
    {#if lost && active?.note && empty}
      <Bar
        name="Notes folder"
        bar={{ text: empty.text, actions: ["folder_retry", "folder_choose"], plain: !!problem, failure: true }}
        onanswer={answer}
      />
    {/if}
    {#if problem}
      <!-- Keyed, so another note's bar or another problem is announced anew. -->
      {#key `${tabs.active} ${problem.text}`}
        <Bar name={title(realPath(tabs.active!))} bar={problem} onanswer={answer} />
      {/key}
    {/if}
    <!-- Out of sight but still laid out, so the note leaving keeps its scroll position. -->
    <div class={["open", { away: !active?.note }]}>
      <Editor
        bind:this={editor}
        path={active?.note ? tabs.active! : undefined}
        text={active?.note?.text}
        caret={active?.caret}
        readOnly={locked}
        zoom={look.zoom}
        onzoom={(zoom) => onlook({ ...look, zoom })}
        onedit={saver.edited}
      />
    </div>
  </div>
{/snippet}

<Layout
  bind:this={layout}
  tabs={strip}
  note={page}
>
  {#snippet list()}
    <FileList
      {library}
      current={tabs.active ?? undefined}
      bind:selected
      bind:expanded
      onopen={openNote}
      onnew={askNew}
    />
  {/snippet}
  {#snippet status()}
    <button aria-haspopup="dialog" aria-expanded={menu !== undefined} onclick={(event) => (menu = event.currentTarget)}>Menu</button>
    <Status state={saveState} failed={failed.size} />
  {/snippet}
</Layout>

{#if question}
  {#key question}
    <Ask question={question.asked} onanswer={answered} />
  {/key}
{/if}
{#if menu}
  <Menu {commands} anchor={menu} onclose={() => (menu = undefined)} />
{/if}
{#if settings}
  <Settings
    theme={look.theme}
    folder={path}
    ontheme={(theme) => onlook({ ...look, theme })}
    onchoose={choose}
    onclose={() => (settings = false)}
  />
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
  /* Where the first line of a note is. */
  .page { position: absolute; inset: 0 0 auto; padding: var(--xl) 64px; }
  .buttons { display: flex; flex-wrap: wrap; gap: var(--sm); }
  .column { display: flex; flex-direction: column; height: 100%; }
  /* Two bars in a small window never squeeze the text away: the area scrolls instead. */
  .open { flex: 1; min-height: calc(var(--xxl) * 2); }
  .away { visibility: hidden; }
</style>
