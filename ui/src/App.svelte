<script lang="ts">
  import type { PendingRecovery } from "../../contract/types/PendingRecovery";
  import type { Engine } from "./engine/engine";
  import Main from "./Main.svelte";
  import { applyTheme } from "./settings/theme";
  import { nameOf, sameFolder, startFolder, type Look, type Recent, type Shell, type Tab } from "./start/shell";
  import Start from "./start/Start.svelte";

  let { engine, shell }: { engine: Engine; shell: Shell } = $props();

  let folders = $state.raw<Recent[]>();
  let pending = $state.raw<PendingRecovery[]>([]);
  // A new object each time, so picking the same folder again reads it again.
  let showing = $state.raw<{ path: string }>();

  let look = $state.raw<Look>({ theme: "windows", zoom: 1 });
  $effect(() => applyTheme(look.theme, document.documentElement));
  function onlook(next: Look) {
    look = next;
    // Only the look is lost if this cannot be written.
    void shell.saveLook(next).catch((error) => console.warn(error));
  }

  // svelte-ignore state_referenced_locally
  shell.load().then(
    ({ theme, zoom, folders: found }) => {
      look = { theme, zoom };
      folders = found;
      const path = startFolder(found);
      if (path) showing = { path };
    },
    () => (folders = []),
  );
  // svelte-ignore state_referenced_locally
  engine.call("pending_recovery", {}).then(
    (found) => (pending = found),
    () => {},
  );

  // The title bar and taskbar say which folder is open.
  $effect(() => {
    if (showing) void shell.setTitle(`${nameOf(showing.path)} - RNotes`).catch((error) => console.warn(error));
  });

  let main = $state<Main>();
  // With no folder open there is no text to lose.
  $effect(() => shell.onClose(async () => (await main?.leave()) ?? true));

  async function choose(ready = async () => true) {
    const path = await shell.pickFolder();
    if (path && (await ready())) showing = { path };
  }

  async function forget(path: string) {
    await shell.forgetFolder(path);
    folders = (await shell.load()).folders;
  }

  // Forgetting a folder on the next start is the only loss if this cannot be written.
  const remember = (path: string) => void shell.openFolder(path).catch((error) => console.warn(error));
  // Read again each time: the list from the start is stale once folders were switched.
  const savedTabs = async (path: string) => (await shell.load()).folders.find((f) => sameFolder(f.path, path));
  const saveTabs = (path: string, tabs: Tab[], active: string | null) =>
    shell.saveTabs(path, tabs, active).catch((error) => console.warn(error));
</script>

{#if showing}
  {#key showing}
    <Main
      bind:this={main}
      {engine}
      path={showing.path}
      onready={remember}
      restore={() => savedTabs(showing!.path)}
      onkeep={(tabs, active) => saveTabs(showing!.path, tabs, active)}
      onchoose={choose}
      {look}
      {onlook}
    />
  {/key}
{:else if folders}
  <Start {folders} {pending} onchoose={() => choose()} onopen={(path) => (showing = { path })} onforget={forget} />
{/if}
