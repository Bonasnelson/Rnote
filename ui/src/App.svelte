<script lang="ts">
  import type { PendingRecovery } from "../../contract/types/PendingRecovery";
  import type { Engine } from "./engine/engine";
  import Main from "./Main.svelte";
  import { startFolder, type Recent, type Shell } from "./start/shell";
  import Start from "./start/Start.svelte";

  let { engine, shell }: { engine: Engine; shell: Shell } = $props();

  let folders = $state.raw<Recent[]>();
  let pending = $state.raw<PendingRecovery[]>([]);
  // A new object each time, so picking the same folder again reads it again.
  let showing = $state.raw<{ path: string }>();

  // svelte-ignore state_referenced_locally
  shell.load().then(
    (found) => {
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

  async function choose() {
    const path = await shell.pickFolder();
    if (path) showing = { path };
  }

  async function forget(path: string) {
    await shell.forgetFolder(path);
    folders = await shell.load();
  }

  // Forgetting a folder on the next start is the only loss if this cannot be written.
  const remember = (path: string) => void shell.openFolder(path).catch((error) => console.warn(error));
</script>

{#if showing}
  {#key showing}
    <Main {engine} path={showing.path} onready={remember} onchoose={choose} />
  {/key}
{:else if folders}
  <Start {folders} {pending} onchoose={choose} onopen={(path) => (showing = { path })} onforget={forget} />
{/if}
