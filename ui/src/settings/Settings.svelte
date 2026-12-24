<script lang="ts">
  import type { Theme } from "../start/shell";
  import Floating from "../theme/Floating.svelte";

  let { theme, folder, ontheme, onchoose, onclose }: {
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
      {#each themes as [id, label] (id)}
        <label>
          <!-- svelte-ignore a11y_autofocus (a modal dialog starts on the current choice) -->
          <input type="radio" name="theme" value={id} checked={theme === id} autofocus={theme === id} onchange={() => ontheme(id)} />
          {label}
        </label>
      {/each}
    </fieldset>
    <h3>Notes folder</h3>
    <p>{folder ?? "No folder open"}</p>
    <button
      class="action"
      onclick={() => {
        close();
        onchoose();
      }}>{folder ? "Change folder" : "Open folder"}</button
    >
    <div class="actions">
      <button class="action primary" onclick={close}>Done</button>
    </div>
  {/snippet}
</Floating>

<style>
  fieldset { margin: 0 0 var(--md); padding: 0; border: 0; }
  legend, h3 { margin: 0 0 var(--sm); padding: 0; font-size: 13px; font-weight: 400; }
  h3 { padding-top: var(--md); border-top: 1px solid var(--border); }
  label { display: flex; align-items: center; gap: var(--sm); min-height: 28px; }
  input { width: 16px; height: 16px; margin: 0; accent-color: var(--accent); }
  p { margin: 0 0 var(--sm); color: var(--muted); overflow-wrap: anywhere; }
  .actions { display: flex; justify-content: flex-end; margin-top: var(--lg); }
</style>
