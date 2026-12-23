<script module lang="ts">
  /** `gap` starts a new group. */
  export type Command = { label: string; keys?: string; gap?: boolean; run: () => void };
</script>

<script lang="ts">
  import Floating from "../theme/Floating.svelte";

  let { commands, heading = "Menu", onclose }: {
    commands: Command[];
    heading?: string;
    onclose: () => void;
  } = $props();

  function onkeydown(event: KeyboardEvent) {
    const move = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!move) return;
    event.preventDefault();
    const items = [...(event.currentTarget as HTMLElement).querySelectorAll("button")];
    const at = items.indexOf(document.activeElement as HTMLButtonElement);
    items[(at + move + items.length) % items.length]?.focus();
  }
</script>

<Floating {heading} {onclose}>
  {#snippet children(close)}
    <!-- svelte-ignore a11y_no_static_element_interactions (arrows only move between its buttons) -->
    <div class="commands" {onkeydown}>
      {#each commands as command (command.label)}
        {#if command.gap}<hr />{/if}
        <button
          onclick={() => {
            close();
            command.run();
          }}
        >
          <span>{command.label}</span>
          <kbd>{command.keys ?? ""}</kbd>
        </button>
      {/each}
    </div>
  {/snippet}
</Floating>

<style>
  .commands { display: flex; flex-direction: column; }
  button { display: flex; justify-content: space-between; align-items: center; height: 28px; border-color: transparent; text-align: left; }
  button:focus-visible { outline-offset: -2px; }
  hr { width: 100%; margin: var(--xs) 0; border: 0; border-top: 1px solid var(--border); }
  kbd { font: inherit; color: var(--muted); }
</style>
