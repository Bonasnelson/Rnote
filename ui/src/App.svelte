<script lang="ts">
  import Layout from "./layout/Layout.svelte";
</script>

<Layout>
  {#snippet list()}{/snippet}
  {#snippet note()}
    <p class="empty open">No note open. Ctrl+P opens one, Ctrl+N writes a new one.</p>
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
