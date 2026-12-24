<script lang="ts">
  import Menu, { type Command } from "../menu/Menu.svelte";
  import { icons } from "../theme/icons";
  import type { Format } from "./format";

  let { locked, onformat }: { locked: boolean; onformat: (what: Format) => void } = $props();

  type Item = { name: string; icon: string; keys?: string; what?: Format; choices?: [string, Format][] };
  const items: Item[] = [
    { name: "Heading", icon: icons.heading, choices: [["Heading 1", "h1"], ["Heading 2", "h2"], ["Heading 3", "h3"]] },
    { name: "List", icon: icons.list, choices: [["Bulleted list", "bullets"], ["Numbered list", "numbers"], ["Task list", "tasks"]] },
    { name: "Bold", icon: icons.bold, keys: "Ctrl+B", what: "bold" },
    { name: "Italic", icon: icons.italic, keys: "Ctrl+I", what: "italic" },
    { name: "Strikethrough", icon: icons.strikethrough, what: "strike" },
    { name: "Link", icon: icons.link, keys: "Ctrl+K", what: "link" },
    { name: "Table", icon: icons.table, what: "table" },
    { name: "Clear formatting", icon: icons.clearFormatting, what: "clear" },
  ];

  /** The one button Tab stops at: the last one that had the focus. */
  let at = $state(0);
  let open = $state.raw<{ heading: string; anchor: HTMLElement; commands: Command[] }>();

  function press(item: Item, anchor: HTMLElement) {
    if (item.what) return onformat(item.what);
    const commands = item.choices!.map(([label, what]) => ({ label, run: () => onformat(what) }));
    open = { heading: item.name, anchor, commands };
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.altKey || event.ctrlKey) return;
    const buttons = [...(event.currentTarget as HTMLElement).querySelectorAll("button")];
    const now = buttons.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowRight: now + 1, ArrowLeft: now - 1, Home: 0, End: buttons.length - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    buttons[(to + buttons.length) % buttons.length]?.focus();
  }
</script>

<!-- A press with the mouse leaves the focus and the selection in the note. Locked, it is not an F6 area. -->
<div
  class="toolbar"
  role="toolbar"
  aria-label="Formatting"
  tabindex="-1"
  data-zone={locked ? undefined : "toolbar"}
  onmousedown={(event) => event.preventDefault()}
  {onkeydown}
>
  {#each items as item, i}
    <button
      aria-label={item.name}
      title={item.keys ? `${item.name} (${item.keys})` : item.name}
      aria-haspopup={item.choices ? "dialog" : undefined}
      tabindex={i === at ? 0 : -1}
      disabled={locked}
      onfocus={() => (at = i)}
      onclick={(event) => press(item, event.currentTarget)}
    >
      {@html item.icon}
      {#if item.choices}{@html icons.chevronDown}{/if}
    </button>
  {/each}
</div>

{#if open}
  <Menu heading={open.heading} commands={open.commands} anchor={open.anchor} onclose={() => (open = undefined)} />
{/if}

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: var(--xs);
    padding: var(--xs) var(--sm);
    border-bottom: 1px solid var(--border);
    background: var(--panel);
  }
  button { display: flex; align-items: center; justify-content: center; gap: var(--xs); min-width: 32px; height: 32px; background: transparent; }
  button:enabled { border-color: transparent; }
  button:enabled:hover { background: var(--surface); }
  button:focus-visible { outline-offset: -2px; }
  button :global(svg) { width: 16px; height: 16px; fill: currentColor; }
</style>
