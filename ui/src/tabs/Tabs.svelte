<script lang="ts">
  import { tick } from "svelte";
  import Menu from "../menu/Menu.svelte";
  import { isDraft } from "../drafts/drafts";
  import { icons } from "../theme/icons";
  import { isTheirs, labels, realPath, type Tabs } from "./tabs";

  let { tabs, root, marked, onopen, onclose, onmove, onplace, onrename, ondelete }: {
    tabs: Tabs;
    /** The notes folder, for the full path in the tooltip. */
    root: string;
    /** Notes that are not saved. */
    marked: ReadonlySet<string>;
    onopen: (path: string, focus?: boolean) => void;
    onclose: (path: string) => void;
    onmove: (path: string, by: 1 | -1) => void;
    onplace: (path: string, over: string) => void;
    onrename: (path: string) => void;
    ondelete: (path: string) => void;
  } = $props();

  let strip = $state<HTMLElement>();
  let menu = $state<string>();
  /** The "More tabs" button, while its list is open. */
  let more = $state.raw<HTMLElement>();
  let dragged: string | undefined;
  const items = $derived(labels(tabs.paths));

  const current = () => strip?.querySelector<HTMLElement>('[aria-selected="true"]');

  let width = $state(0);
  let before = $state(false);
  let after = $state(false);
  /** Which edges have tabs out of view. */
  function edges() {
    if (!strip) return;
    before = strip.scrollLeft > 0;
    after = strip.scrollLeft + strip.clientWidth < strip.scrollWidth - 1;
  }
  $effect(() => {
    void [tabs, width];
    current()?.parentElement!.scrollIntoView({ block: "nearest", inline: "nearest" });
    edges();
  });

  async function move(path: string, by: 1 | -1) {
    onmove(path, by);
    // Moving an element takes its focus away.
    await tick();
    current()?.focus();
  }

  function drag(event: PointerEvent, over: string) {
    if (!dragged || dragged === over || !(event.buttons & 1)) return;
    onplace(dragged, over);
    // As in a browser, the tab being dragged is the one shown.
    onopen(dragged);
  }

  async function onkeydown(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.shiftKey) return;
    const count = tabs.paths.length;
    const at = tabs.paths.indexOf(tabs.active!);
    const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: count - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    onopen(tabs.paths[(to + count) % count]!, false);
    await tick();
    current()?.focus();
  }
</script>

<svelte:window onpointerup={() => (dragged = undefined)} />

<div class="row">
{#if items.length}
  <!-- svelte-ignore a11y_interactive_supports_focus (the tabs take focus) -->
  <div
    class={["strip", { before, after }]}
    role="tablist"
    aria-label="Open notes"
    bind:this={strip}
    bind:clientWidth={width}
    {onkeydown}
    onscroll={edges}
    onwheel={(event) => (strip!.scrollLeft += event.deltaY)}
  >
    {#each items as item (item.path)}
      <!-- svelte-ignore a11y_no_static_element_interactions (middle click and dragging add to the buttons) -->
      <div
        class={["tab", { active: item.path === tabs.active }]}
        onmousedown={(event) => event.button === 1 && event.preventDefault()}
        onauxclick={(event) => event.button === 1 && onclose(item.path)}
        onpointerenter={(event) => drag(event, item.path)}
      >
        <button
          class="name"
          role="tab"
          aria-selected={item.path === tabs.active}
          tabindex={item.path === tabs.active ? 0 : -1}
          title={isDraft(item.path) ? item.name : `${root}\\${realPath(item.path).replaceAll("/", "\\")}`}
          onpointerdown={(event) => event.button === 0 && (dragged = item.path)}
          onclick={() => onopen(item.path)}
          oncontextmenu={(event) => {
            event.preventDefault();
            menu = item.path;
          }}
        >
          {#if marked.has(item.path)}<span class="mark">{@html icons.warning}</span>{/if}
          <span class="text">{item.name}</span>
          {#if item.folder}<span class="folder">{item.folder}</span>{/if}
          {#if marked.has(item.path)}<span class="said">, not saved</span>{/if}
        </button>
        <button
          class="close"
          tabindex="-1"
          aria-label="Close {item.name}"
          title="Close (Ctrl+W)"
          onclick={() => onclose(item.path)}>{@html icons.dismiss}</button
        >
      </div>
    {/each}
  </div>
  {#if before || after}
    <button
      class="more"
      aria-haspopup="dialog"
      aria-expanded={more !== undefined}
      aria-label="More tabs"
      title="More tabs"
      onclick={(event) => (more = event.currentTarget)}>{@html icons.chevronDown}</button
    >
  {/if}
{/if}
</div>

{#if more}
  <Menu
    heading="More tabs"
    anchor={more}
    commands={items.map((item) => ({
      label: marked.has(item.path) ? `${item.name}, not saved` : item.name,
      keys: item.folder,
      run: () => onopen(item.path),
    }))}
    onclose={() => (more = undefined)}
  />
{/if}

{#if menu !== undefined}
  {const path = $derived(menu)}
  <Menu
    heading={items.find((item) => item.path === path)?.name}
    commands={[
      { label: "Close", keys: "Ctrl+W", run: () => onclose(path) },
      { label: "Move left", run: () => move(path, -1) },
      { label: "Move right", run: () => move(path, 1) },
      // A draft has no file, and "theirs" is only a view of one.
      ...(isDraft(path) || isTheirs(path) ? [] : [
        { label: "Rename", gap: true, keys: "F2", run: () => onrename(path) },
        { label: "Delete", keys: "Ctrl+Shift+Delete", run: () => ondelete(path) },
      ]),
    ]}
    onclose={() => (menu = undefined)}
  />
{/if}

<style>
  .row { display: flex; min-height: 33px; border-bottom: 1px solid var(--border); }
  .strip { display: flex; flex: 1; min-width: 0; overflow-x: auto; scrollbar-width: none; }
  .more { display: flex; flex: none; align-items: center; justify-content: center; width: 32px; padding: 0; border: 0; border-left: 1px solid var(--border); border-radius: 0; background: transparent; }
  .more:hover, .more[aria-expanded="true"] { background: var(--wash); }
  .more:focus-visible { outline-offset: -2px; }
  .more :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  /* The faded edge says there are more tabs; the padding keeps the current one clear of it. */
  .strip {
    --before: 0px;
    --after: 0px;
    scroll-padding-inline: var(--xl);
    mask-image: linear-gradient(to right, transparent, black var(--before), black calc(100% - var(--after)), transparent);
  }
  .before { --before: var(--xl); }
  .after { --after: var(--xl); }
  .tab {
    display: flex;
    flex: 0 1 200px;
    align-items: center;
    min-width: 128px;
    height: 32px;
    padding-right: var(--xs);
    border-right: 1px solid var(--border);
    color: var(--muted);
    user-select: none;
  }
  .tab.active { background: var(--surface); color: var(--text); font-weight: 600; }
  .tab > button { border: 0; background: transparent; color: inherit; }
  .tab > .close:hover { background: var(--wash); }
  .name { display: flex; flex: 1; align-items: center; gap: var(--xs); min-width: 0; height: 100%; }
  .name:focus-visible { outline-offset: -2px; }
  .text, .folder { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .folder { flex-shrink: 2; color: var(--muted); font-weight: 400; }
  .close { display: flex; flex: none; align-items: center; justify-content: center; width: 24px; height: 24px; padding: 0; }
  .mark, .close :global(svg), .mark :global(svg) { display: flex; flex: none; width: 16px; height: 16px; fill: currentColor; }
  .mark { color: var(--error); }
</style>
