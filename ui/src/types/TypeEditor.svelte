<!-- The note types of the folder: their properties and the text a new record starts with. -->
<script lang="ts">
  import type { PropertyDef } from "../../../contract/types/PropertyDef";
  import type { PropertyKind } from "../../../contract/types/PropertyKind";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { aggregates, kinds, listed, ofChoices, sameName, viaChoices, withKind, worked } from "./logic";
  import type { TypeStore } from "./store";

  let { store, onclose }: { store: TypeStore; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  const draft = store.state;
  let chosen = $state(0);
  const at = $derived(Math.min(chosen, $draft.types.length - 1));
  const type = $derived($draft.types[at]);
  const vias = $derived(type ? viaChoices($draft.types, type) : []);

  function property(index: number, changes: Partial<PropertyDef>) {
    store.edit((types) => Object.assign(types[at].properties[index], changes));
  }
  function kind(index: number, next: PropertyKind) {
    store.edit((types) => (types[at].properties[index] = withKind(types[at].properties[index], next)));
  }
  function move(index: number, by: number) {
    store.edit((types) => {
      const all = types[at].properties;
      all.splice(index + by, 0, ...all.splice(index, 1));
    });
  }
  /** A name not taken yet, so a new thing can be saved as it is. */
  function fresh(stem: string, taken: { name: string }[]) {
    let name = stem;
    for (let n = 2; taken.some((one) => sameName(one.name, name)); n++) name = `${stem} ${n}`;
    return name;
  }
  function addType() {
    chosen = $draft.types.length;
    store.edit((types) => types.push({ name: fresh("new type", types), properties: [], template: "" }));
  }
  const addProperty = () =>
    store.edit((types) => types[at].properties.push({ name: fresh("property", types[at].properties), kind: "text", options: [] }));

  const targetOf = (p: PropertyDef) => $draft.types.find((t) => sameName(p.target, t.name));
  /** The values "done" can be, when the property lists them. */
  function doneValues(p: PropertyDef) {
    const found = targetOf(p)?.properties.find((o) => o.name === p.depends?.property);
    if (found?.kind === "checkbox") return ["true", "false"];
    return found && listed(found.kind) ? found.options.filter(Boolean) : null;
  }
  function waits(index: number, p: PropertyDef, on: boolean) {
    const first = targetOf(p)?.properties.find((o) => !worked(o.kind));
    property(index, { depends: on ? { property: first?.name ?? "", done: first?.kind === "checkbox" ? "true" : "" } : undefined });
  }
</script>

<Floating heading="Note types" large {onclose}>
  {#snippet children(close)}
    {#if $draft.status === "loading"}
      <p class="note" role="status">Opening…</p>
    {:else if $draft.status === "failed"}
      <p class="problem" role="alert">{@html icons.warning}<span>{$draft.error}</span></p>
    {:else if $draft.problem}
      <p class="problem" role="alert">{@html icons.warning}<span>The note types cannot be read, so nothing is changed: {$draft.problem}</span></p>
    {:else}
      {#if $draft.conflict}
        <div class="bar" role="alert">
          {@html icons.warning}<span>The note types were changed outside RNotes.</span>
          <button class="action" onclick={() => void store.discard()}>Use theirs</button>
          <button class="action" onclick={() => void store.keepMine()}>Keep mine</button>
        </div>
      {/if}
      <div class="editor">
        <nav aria-label="Note types">
          {#each $draft.types as one, index (index)}
            <button class="name" aria-current={index === at ? "true" : undefined} onclick={() => (chosen = index)}>{one.name || "(no name)"}</button>
          {/each}
          <button onclick={addType}>New type</button>
        </nav>
        {#if !type}
          <p class="note">There are no note types. Use “New type” to make one.</p>
        {:else}
          <section aria-label={type.name}>
            <label>
              Type name
              <input type="text" spellcheck="false" value={type.name} oninput={(event) => store.edit((types) => (types[at].name = event.currentTarget.value))} />
            </label>
            <ul aria-label="Properties">
              {#each type.properties as p, index (index)}
                <li>
                  <div class="row">
                    <input type="text" spellcheck="false" aria-label="Property name" value={p.name} oninput={(event) => property(index, { name: event.currentTarget.value })} />
                    <select aria-label="Kind of {p.name}" value={p.kind} onchange={(event) => kind(index, event.currentTarget.value as PropertyKind)}>
                      {#each kinds as one (one)}<option value={one}>{one}</option>{/each}
                    </select>
                    <button class="round" aria-label="Move {p.name} up" title="Move up" disabled={index === 0} onclick={() => move(index, -1)}>{@html icons.chevronUp}</button>
                    <button class="round" aria-label="Move {p.name} down" title="Move down" disabled={index === type.properties.length - 1} onclick={() => move(index, 1)}>{@html icons.chevronDown}</button>
                    <button class="round" aria-label="Remove {p.name}" title="Remove property" onclick={() => store.edit((types) => types[at].properties.splice(index, 1))}>{@html icons.dismiss}</button>
                  </div>
                  {#if listed(p.kind)}
                    <label>
                      Options, one on each line
                      <textarea rows="3" value={p.options.join("\n")} oninput={(event) => property(index, { options: event.currentTarget.value ? event.currentTarget.value.split("\n") : [] })}></textarea>
                    </label>
                  {:else if p.kind === "relation"}
                    <div class="row">
                      <label>
                        Links to notes of type
                        <select value={p.target ?? ""} onchange={(event) => property(index, { target: event.currentTarget.value || undefined, depends: undefined })}>
                          <option value="">Choose…</option>
                          {#each $draft.types as one, i (i)}<option value={one.name}>{one.name}</option>{/each}
                        </select>
                      </label>
                      <label class="check">
                        <input type="checkbox" checked={!!p.depends} disabled={!targetOf(p)} onchange={(event) => waits(index, p, event.currentTarget.checked)} />
                        Blocked until they are done
                      </label>
                    </div>
                    {#if p.depends}
                      {const values = $derived(doneValues(p))}
                      <div class="row">
                        <label>
                          Done when their
                          <select value={p.depends.property} onchange={(event) => property(index, { depends: { property: event.currentTarget.value, done: "" } })}>
                            {#each targetOf(p)?.properties.filter((o) => !worked(o.kind)) ?? [] as o (o.name)}<option value={o.name}>{o.name}</option>{/each}
                          </select>
                        </label>
                        <label>
                          is
                          {#if values}
                            <select value={p.depends.done} onchange={(event) => property(index, { depends: { property: p.depends!.property, done: event.currentTarget.value } })}>
                              <option value="">Choose…</option>
                              {#each values as value (value)}<option {value}>{value}</option>{/each}
                            </select>
                          {:else}
                            <input type="text" value={p.depends.done} oninput={(event) => property(index, { depends: { property: p.depends!.property, done: event.currentTarget.value } })} />
                          {/if}
                        </label>
                      </div>
                    {/if}
                  {:else if p.kind === "rollup"}
                    <div class="row">
                      <label>
                        Follows
                        <select value={p.via ?? ""} onchange={(event) => property(index, { via: event.currentTarget.value || undefined, of: undefined })}>
                          <option value="">Choose…</option>
                          {#each vias as via (via.value)}<option value={via.value}>{via.label}</option>{/each}
                        </select>
                      </label>
                      <label>
                        Works out the
                        <select value={p.aggregate} onchange={(event) => property(index, { aggregate: event.currentTarget.value as PropertyDef["aggregate"], of: undefined })}>
                          {#each aggregates as [value, label] (value)}<option {value}>{label}</option>{/each}
                        </select>
                      </label>
                      {#if p.aggregate !== "count"}
                        <label>
                          Of
                          <select value={p.of ?? ""} onchange={(event) => property(index, { of: event.currentTarget.value || undefined })}>
                            <option value="">Choose…</option>
                            {#each ofChoices(vias.find((v) => v.value === p.via)?.target, p.aggregate) as name (name)}<option value={name}>{name}</option>{/each}
                          </select>
                        </label>
                      {/if}
                    </div>
                  {:else if p.kind === "formula"}
                    <label>
                      Formula
                      <input type="text" spellcheck="false" placeholder={"{price} * {count}"} value={p.formula ?? ""} oninput={(event) => property(index, { formula: event.currentTarget.value })} />
                    </label>
                    <p class="note">{"{property}"}, numbers, "text", + - * /, comparisons, and, or, not, if, concat, min, max, round, days, empty, today. It may use formulas listed above it.</p>
                  {/if}
                </li>
              {/each}
            </ul>
            <button onclick={addProperty}>Add property</button>
            <label>
              Text a new note starts with
              <textarea rows="4" value={type.template} oninput={(event) => store.edit((types) => (types[at].template = event.currentTarget.value))}></textarea>
            </label>
            <p class="note">Renaming a type or a property does not rename it in notes or views that already use it.</p>
            <button class="quiet" onclick={() => store.edit((types) => types.splice(at, 1))}>Delete type</button>
          </section>
        {/if}
      </div>
    {/if}
    {#if $draft.status === "ready" && $draft.error}<p class="problem" role="alert">{@html icons.warning}<span>{$draft.error}</span></p>{/if}
    <div class="actions">
      <span class="note" role="status">{$draft.dirty ? "Not saved. Your changes are kept until you save or discard them." : ""}</span>
      {#if $draft.dirty}<button class="action" onclick={() => void store.discard()}>Discard changes</button>{/if}
      <button class="action primary" disabled={!$draft.dirty || !!$draft.problem} onclick={() => void store.save()}>Save</button>
      <button class="action" onclick={close}>Close</button>
    </div>
  {/snippet}
</Floating>

<style>
  .editor { display: flex; flex: 1; gap: var(--md); min-height: 0; }
  nav { display: flex; flex-direction: column; flex: none; gap: var(--xs); width: 160px; overflow-y: auto; padding: 2px; }
  .name { min-height: 36px; background: transparent; text-align: left; }
  .name[aria-current] { background: var(--panel); font-weight: 650; }
  section { flex: 1; min-width: 0; overflow-y: auto; padding: 2px var(--sm) 2px 2px; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { padding: var(--sm) 0; border-bottom: 1px solid var(--border); }
  label { display: flex; flex: 1; flex-direction: column; gap: var(--xs); min-width: 160px; margin: var(--sm) 0; color: var(--muted); }
  input, select, textarea { color: var(--text); }
  textarea { width: 100%; padding: var(--sm) 12px; border: 1px solid var(--edge); border-radius: var(--radius-sm); background: var(--panel); font: inherit; resize: vertical; }
  .row { display: flex; flex-wrap: wrap; align-items: flex-end; gap: var(--sm); }
  .row > input, .row > select { flex: 1; width: auto; min-width: 120px; }
  .check { flex-direction: row; align-items: center; gap: var(--sm); min-height: 36px; }
  .check input { width: 16px; height: 16px; accent-color: var(--accent); }
  .round { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; color: var(--muted); }
  .round:disabled { opacity: 0.4; }
  .round :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .quiet { margin-top: var(--md); background: transparent; color: var(--muted); }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); padding-bottom: var(--sm); }
  .bar :global(svg) { width: 16px; height: 16px; fill: var(--error); }
  .note { margin: var(--sm) 0; color: var(--muted); }
  .actions { display: flex; flex-wrap: wrap; justify-content: flex-end; align-items: center; gap: var(--sm); margin-top: auto; padding-top: var(--md); }
  .actions span { flex: 1; min-width: 160px; margin: 0; }
  @media (max-width: 600px) {
    .editor { flex-direction: column; }
    nav { flex-direction: row; flex-wrap: wrap; width: auto; max-height: 30%; }
  }
  @media (pointer: coarse) {
    input:not([type="checkbox"]), select, button { min-height: 44px; }
    .round { width: 44px; height: 44px; }
    .check { min-height: 44px; }
    .check input { width: 24px; height: 24px; }
  }
</style>
