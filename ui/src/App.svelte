<script lang="ts">
  import type { PendingRecovery } from "../../contract/types/PendingRecovery";
  import { createDrafts } from "./drafts/drafts";
  import type { Engine } from "./engine/engine";
  import Main from "./Main.svelte";
  import { applyTheme } from "./settings/theme";
  import Threads from "./theme/Threads.svelte";
  import { nameOf, sameFolder, startFolder, type Look, type Recent, type Shell, type Tab, type TagColor } from "./start/shell";
  import WindowButtons from "./window/Buttons.svelte";

  let { engine, shell }: { engine: Engine; shell: Shell } = $props();

  let folders = $state.raw<Recent[]>();
  let pending = $state.raw<PendingRecovery[]>([]);
  // A new object each time, so picking the same folder again reads it again.
  type Finish = { id: number; file: string; close: boolean };
  let showing = $state.raw<{ path: string | null; finish?: Finish }>();
  // svelte-ignore state_referenced_locally
  const drafts = createDrafts(shell);
  // Drafts that cannot be read now are read again before the first write, so none is lost.
  // svelte-ignore state_referenced_locally
  const draftsRead = drafts.load().catch((error) => console.warn(error));

  let look = $state.raw<Look>({ theme: "dark", zoom: 1 });
  $effect(() => applyTheme(look.theme, document.documentElement));
  function onlook(next: Look) {
    look = next;
    // Only the look is lost if this cannot be written.
    void shell.saveLook(next).catch((error) => console.warn(error));
  }

  let tagColors = $state.raw<Record<string, TagColor>>({});
  function ontagcolor(name: string, color: TagColor) {
    tagColors = { ...tagColors, [name.toLowerCase()]: color };
    void shell.setTagColor(name, color).catch((error) => console.warn(error));
  }

  async function show(path: string | null) {
    await draftsRead;
    showing = { path };
  }
  // svelte-ignore state_referenced_locally
  shell.load().then(
    ({ theme, zoom, folders: found, tagColors: colors }) => {
      look = { theme, zoom };
      tagColors = colors;
      folders = found;
      void show(startFolder(found));
    },
    () => {
      folders = [];
      void show(null);
    },
  );
  // svelte-ignore state_referenced_locally
  engine.call("pending_recovery", {}).then(
    (found) => (pending = found),
    () => {},
  );

  // The title bar and taskbar say which folder is open.
  $effect(() => {
    if (!showing) return;
    const title = showing.path ? `${nameOf(showing.path)} - RNotes` : "RNotes";
    void shell.setTitle(title).catch((error) => console.warn(error));
  });

  let main = $state<Main>();
  // With no folder open there is no text to lose.
  $effect(() => shell.onClose(async () => (await main?.quit()) ?? true));
  $effect(() => shell.onDrop((paths) => void main?.drop(paths)));

  async function choose(ready = async () => true, picked?: string) {
    const path = picked ?? (await shell.pickFolder());
    if (path && (await ready())) showing = { path };
  }

  async function saveElsewhere(ready: () => Promise<boolean>, finish: Finish, path: string) {
    if (await ready()) showing = { path, finish };
  }

  async function reload() {
    folders = (await shell.load()).folders;
  }

  async function forget(path: string) {
    await shell.forgetFolder(path);
    await reload();
  }

  // Forgetting a folder on the next start is the only loss if this cannot be written.
  const remember = (path: string) => void shell.openFolder(path).then(reload).catch((error) => console.warn(error));
  // Read again each time: the list from the start is stale once folders were switched.
  const savedTabs = async (path: string) => (await shell.load()).folders.find((f) => sameFolder(f.path, path));
  const saveTabs = (path: string, tabs: Tab[], active: string | null) =>
    shell.saveTabs(path, tabs, active).catch((error) => console.warn(error));
</script>

<Threads />
<!-- Outside the keyed block, so the buttons stay when another folder is opened. -->
<div class="frame"><WindowButtons frame={shell.frame} /></div>
{#if showing}
  {#key showing}
    <Main
      bind:this={main}
      {engine}
      path={showing.path}
      {drafts}
      finish={showing.finish}
      pickSave={(folder) => shell.pickSave(folder)}
      openUrl={(url) => shell.openUrl(url)}
      onsave={saveElsewhere}
      folders={folders ?? []}
      {pending}
      onforget={forget}
      onready={remember}
      restore={() => savedTabs(showing!.path!)}
      onkeep={(tabs, active) => saveTabs(showing!.path!, tabs, active)}
      onchoose={choose}
      {look}
      {onlook}
      {tagColors}
      {ontagcolor}
    />
  {/key}
{/if}

<style>
  .frame { position: fixed; top: 0; right: 0; z-index: 2; }
</style>
