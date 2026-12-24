<script lang="ts">
  // The minimise, maximise and close buttons. Windows draws none, as the app draws its own title bar.
  import maximize from "@fluentui/svg-icons/icons/maximize_16_regular.svg?raw";
  import restore from "@fluentui/svg-icons/icons/square_multiple_16_regular.svg?raw";
  import minimize from "@fluentui/svg-icons/icons/subtract_16_regular.svg?raw";
  import type { Frame } from "../start/shell";
  import { icons } from "../theme/icons";

  let { frame }: { frame: Frame } = $props();

  let maximized = $state(false);
  $effect(() => frame.onMaximized((now) => (maximized = now)));

  const act = (run: () => Promise<void>) => () => void run().catch((error) => console.warn(error));
</script>

<!-- As in every window, Tab skips these: Windows has keys for them (Alt+F4, Win+Up, Win+Down). -->
<div class="window">
  <button tabindex="-1" aria-label="Minimise" title="Minimise" onclick={act(() => frame.minimize())}>{@html minimize}</button>
  <button
    tabindex="-1"
    aria-label={maximized ? "Restore" : "Maximise"}
    title={maximized ? "Restore" : "Maximise"}
    onclick={act(() => frame.toggleMaximize())}
  >
    {#key maximized}<span>{@html maximized ? restore : maximize}</span>{/key}
  </button>
  <button class="close" tabindex="-1" aria-label="Close" title="Close" onclick={act(() => frame.close())}>{@html icons.dismiss}</button>
</div>

<style>
  .window { display: flex; flex: none; height: 48px; }
  /* The whole corner takes the press; what lights up is a circle inside it. */
  button { position: relative; display: grid; place-items: center; width: 40px; height: 100%; padding: 0; border: 0; border-radius: 0; background: transparent; }
  button::before { content: ""; position: absolute; top: 50%; left: 50%; width: 32px; height: 32px; margin: -16px; border-radius: 50%; background: var(--border); opacity: 0; transform: scale(0.6); transition: opacity var(--fast) ease-out, transform var(--base) var(--out); }
  button:hover::before { opacity: 1; transform: none; }
  .close::before { background: var(--error); }
  .close:hover { color: var(--surface); }
  span { display: grid; animation: turn var(--base) var(--out); }
  button :global(svg) { position: relative; width: 16px; height: 16px; fill: currentColor; }
  @keyframes turn { from { opacity: 0; transform: scale(0.6); } }
</style>
