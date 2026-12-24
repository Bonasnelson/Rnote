<script module lang="ts">
  /** `gap` starts a new group; `current` is where the person is now; `icon` is one of `icons`. */
  export type Command = { label: string; icon?: string; keys?: string; gap?: boolean; current?: boolean; run: () => void };
</script>

<script lang="ts">
  import Floating from "../theme/Floating.svelte";

  let { commands, heading = "Menu", anchor, onclose }: {
    commands: Command[];
    heading?: string;
    anchor?: HTMLElement;
    onclose: () => void;
  } = $props();

  // The names line up, also those without an icon.
  const iconed = $derived(commands.some((command) => command.icon));

  function onkeydown(event: KeyboardEvent) {
    const move = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!move) return;
    event.preventDefault();
    const items = [...(event.currentTarget as HTMLElement).querySelectorAll("button")];
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    items[(at + move + items.length) % items.length]?.focus();
  }
</script>

<Floating {heading} {anchor} {onclose}>
  {#snippet children(close)}
    <!-- svelte-ignore a11y_no_static_element_interactions (arrows only move between its buttons) -->
    <div class="commands" {onkeydown}>
      <!-- Not keyed: the list of tabs can hold one name twice, in two folders. -->
      {#each commands as command, i}
        {#if command.gap}<hr />{/if}
        <button
          style:--turn={i}
          aria-current={command.current || undefined}
          onclick={() => {
            close();
            command.run();
          }}
        >
          {#if iconed}<span class="icon" aria-hidden="true">{@html command.icon ?? ""}</span>{/if}
          <span class="label">{command.label}</span>
          <kbd>{command.keys ?? ""}</kbd>
        </button>
      {/each}
    </div>
  {/snippet}
</Floating>

<style>
  .commands { display: flex; flex-direction: column; }
  button { display: flex; align-items: center; gap: var(--md); flex: none; height: 36px; background: transparent; text-align: left; animation: arrive var(--slow) var(--out) calc(min(var(--turn), 10) * 16ms) backwards; }
  button:hover { background: var(--panel); }
  button[aria-current] { background: var(--wash); color: var(--accent); font-weight: 600; }
  span, kbd { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .label { flex: 1; }
  .icon { display: grid; flex: none; width: 16px; height: 16px; color: var(--muted); }
  .icon :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  button:focus-visible { outline-offset: -2px; }
  hr { width: 100%; margin: var(--xs) 0; border: 0; border-top: 1px solid var(--border); }
  kbd { font: inherit; color: var(--muted); }
  @keyframes arrive { from { opacity: 0; transform: translateY(8px); } }
</style>
