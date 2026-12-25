<script lang="ts">
  import AiSettings from "../ai/AiSettings.svelte";
  import type { AiStore } from "../ai/store";
  import CalendarLink from "../calendar/CalendarLink.svelte";
  import type { Engine } from "../engine/engine";
  import type { Theme } from "../start/shell";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import PlantUml from "./PlantUml.svelte";
  import Reminders from "./Reminders.svelte";

  let { engine, theme, folder, ai, ontheme, onchoose, onclose }: {
    engine: Engine;
    ai: AiStore;
    theme: Theme;
    folder: string | null;
    ontheme: (theme: Theme) => void;
    onchoose: () => void;
    onclose: () => void;
  } = $props();

  const themes = [
    ["windows", "Same as Windows"],
    ["light", "Light"],
    ["dark", "Dark"],
  ] as const;
</script>

<Floating heading="Settings" {onclose}>
  {#snippet children(close)}
    <fieldset>
      <legend>Theme</legend>
      <div class="themes" style:--at={themes.findIndex(([id]) => id === theme)}>
        {#each themes as [id, label] (id)}
          <label class={{ on: theme === id }}>
            <!-- svelte-ignore a11y_autofocus (a modal dialog starts on the current choice) -->
            <input type="radio" name="theme" value={id} checked={theme === id} autofocus={theme === id} onchange={() => ontheme(id)} />
            {label}
          </label>
        {/each}
      </div>
    </fieldset>
    <h3>Notes folder</h3>
    <div class="folder">
      <p>{@html icons.folder}<span>{folder ?? "No folder open"}</span></p>
      <button
        class="action"
        onclick={() => {
          close();
          onchoose();
        }}>{folder ? "Change folder" : "Open folder"}</button
      >
    </div>
    <CalendarLink {engine} />
    <Reminders {engine} />
    <PlantUml />
    <AiSettings store={ai} />
    <div class="actions">
      <button class="action primary" onclick={close}>Done</button>
    </div>
  {/snippet}
</Floating>

<style>
  fieldset { margin: 0 0 var(--lg); padding: 0; border: 0; }
  legend, h3 { margin: 0 0 var(--sm); padding: 0; font-size: 14px; font-weight: 650; }
  /* One choice of three: the pill of the current tab slides between them. */
  .themes { position: relative; isolation: isolate; display: grid; grid-template-columns: 4fr 3fr 3fr; padding: var(--xs); border-radius: var(--radius-lg); background: var(--panel); }
  .themes::before { content: ""; position: absolute; z-index: -1; inset: var(--xs); background: var(--pill); clip-path: inset(0 calc(60% - var(--at) * 30%) 0 calc(min(var(--at), 1) * 40% + max(var(--at) - 1, 0) * 30%) round var(--radius-md)); transition: clip-path var(--slow) var(--spring); }
  label { position: relative; display: grid; place-items: center; min-height: 36px; padding: 0 var(--xs); border-radius: var(--radius-md); color: var(--muted); font-size: 13px; font-weight: 600; line-height: 1.2; text-align: center; transition: color var(--base) ease-out; }
  label:hover { color: var(--text); }
  label.on { color: var(--on-pill); }
  label:has(:focus-visible) { outline: 2px solid var(--accent); outline-offset: 2px; }
  /* Not seen but over the whole label, so a theme spreads from the middle of its choice. */
  input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; }
  .folder { display: flex; align-items: flex-start; gap: var(--sm); }
  .folder button { flex: none; }
  p { display: flex; flex: 1; align-items: flex-start; gap: var(--sm); min-width: 0; margin: 0; padding: var(--sm) 12px; border-radius: var(--radius-sm); background: var(--panel); color: var(--muted); overflow-wrap: anywhere; }
  p :global(svg) { flex: none; width: 16px; height: 20px; fill: currentColor; }
  .actions { display: flex; justify-content: flex-end; margin-top: var(--lg); }
  @media (forced-colors: active) {
    label.on { outline: 2px solid Highlight; outline-offset: -2px; }
  }
</style>
