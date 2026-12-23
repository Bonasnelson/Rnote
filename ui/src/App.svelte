<script lang="ts">
  import type { Note } from "../../contract/types/Note";
  import { demo } from "./demo";
  import Editor from "./editor/Editor.svelte";
  import { createFake } from "./engine/fake";
  import Layout from "./layout/Layout.svelte";

  const engine = createFake({ "Field notes.md": demo });
  let open = $state.raw<Note>();
  engine.call("read_note", { path: "Field notes.md" }).then((note) => (open = note));
</script>

<Layout>
  {#snippet list()}{/snippet}
  {#snippet note()}
    {#if open}
      <Editor path={open.path} text={open.text} />
    {:else}
      <p class="empty open">No note open. Ctrl+P opens one, Ctrl+N writes a new one.</p>
    {/if}
  {/snippet}
  {#snippet margin()}
    <section>
      <h2>Links here</h2>
      <p class="empty">Links not counted yet.</p>
    </section>
    <section>
      <h2>Links from this note</h2>
      <p class="empty">Links not counted yet.</p>
    </section>
  {/snippet}
</Layout>

<style>
  .empty { margin: 0 0 var(--lg); color: var(--muted); }
  .open { padding: var(--lg); }
</style>
