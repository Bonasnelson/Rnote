<!-- The automation rules of the folder: when a record of a type is made or changed, what else to write. -->
<script lang="ts">
  import type { Automation } from "../../../contract/types/Automation";
  import type { PropertyDef } from "../../../contract/types/PropertyDef";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { sameName } from "../types/logic";
  import { newRule, settable, startValue, type RuleStore } from "./store";

  let { store, onclose }: { store: RuleStore; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  const draft = store.state;
  let chosen = $state(0);
  const at = $derived(Math.min(chosen, $draft.rules.length - 1));
  const rule = $derived($draft.rules[at]);
  const type = $derived($draft.types.find((one) => sameName(rule?.note_type, one.name)));
  const properties = $derived(settable(type));
  const named = (name: string) => properties.find((one) => sameName(name, one.name));
  const unused = $derived(properties.filter((one) => !rule?.set.some((other) => sameName(other.name, one.name))));
  const usable = $derived($draft.types.filter((one) => settable(one).length));

  const edit = (change: (rule: Automation) => void) => store.edit((rules) => change(rules[at]!));
  function add() {
    const made = newRule($draft.types, $draft.rules);
    if (!made) return;
    chosen = $draft.rules.length;
    store.edit((rules) => void rules.push(made));
  }
  /** Another type has other properties, so the rule starts over. */
  function retype(name: string) {
    const first = settable($draft.types.find((one) => one.name === name))[0]!;
    edit((rule) => Object.assign(rule, { note_type: name, trigger: { on: "created" }, set: [{ name: first.name, value: startValue(first) }] }));
  }
  function when(on: string) {
    const first = properties[0];
    edit((rule) => (rule.trigger = on === "set" && first ? { on: "set", property: first.name, value: startValue(first) } : { on: "created" }));
  }
</script>

{#snippet value(property: PropertyDef | undefined, current: string, label: string, onchange: (value: string) => void, emptyText: string)}
  {#if property && (property.kind === "status" || property.kind === "select" || property.kind === "checkbox")}
    {const options = $derived(property.kind === "checkbox" ? ["true", "false"] : property.options)}
    <select aria-label={label} value={current} onchange={(event) => onchange(event.currentTarget.value)}>
      <option value="">{emptyText}</option>
      {#each options as option (option)}<option value={option}>{option}</option>{/each}
      {#if current && !options.includes(current)}<option value={current}>{current}</option>{/if}
    </select>
  {:else}
    <input type="text" aria-label={label} spellcheck="false" value={current} placeholder={property?.kind === "date" ? "2026-12-31, today or today+7" : emptyText} oninput={(event) => onchange(event.currentTarget.value)} />
  {/if}
{/snippet}

<Floating heading="Automation" large {onclose}>
  {#snippet children(close)}
    {#if $draft.status === "loading"}
      <p class="note" role="status">Opening…</p>
    {:else if $draft.status === "failed"}
      <p class="problem" role="alert">{@html icons.warning}<span>{$draft.error}</span></p>
    {:else if $draft.unreadable}
      <p class="problem" role="alert">{@html icons.warning}<span>The rules cannot be read, so nothing is changed: {$draft.problem}</span></p>
    {:else}
      {#if $draft.conflict}
        <div class="bar" role="alert">
          {@html icons.warning}<span>The rules were changed outside RNotes.</span>
          <button class="action" onclick={() => void store.discard()}>Use theirs</button>
          <button class="action" onclick={() => void store.keepMine()}>Keep mine</button>
        </div>
      {/if}
      {#if $draft.problem}
        <p class="problem" role="alert">{@html icons.warning}<span>A rule does not fit its type and does not run. {$draft.problem}</span></p>
      {/if}
      <div class="editor">
        <nav aria-label="Rules">
          {#each $draft.rules as one, index (index)}
            <button class="name" aria-current={index === at ? "true" : undefined} onclick={() => (chosen = index)}>{one.name || "(no name)"}</button>
          {/each}
          <button disabled={!usable.length} onclick={add}>New rule</button>
        </nav>
        {#if !rule}
          <p class="note">
            {usable.length ? "There are no rules. Use “New rule” to make one." : "A rule writes properties of a note type. Add a type with a property in “Note types” first."}
          </p>
        {:else}
          <section aria-label={rule.name}>
            <label>Name <input type="text" spellcheck="false" value={rule.name} oninput={(event) => edit((rule) => (rule.name = event.currentTarget.value))} /></label>
            <label>Note type
              <select value={type?.name ?? rule.note_type} onchange={(event) => retype(event.currentTarget.value)}>
                {#each usable as one (one.name)}<option value={one.name}>{one.name}</option>{/each}
                {#if !type}<option value={rule.note_type}>{rule.note_type} (no such type)</option>{/if}
              </select>
            </label>

            <label>When
              <select value={rule.trigger.on} onchange={(event) => when(event.currentTarget.value)}>
                <option value="created">A note of this type is made</option>
                <option value="set" disabled={!properties.length}>A property is changed to a value</option>
              </select>
            </label>
            {#if rule.trigger.on === "set"}
              {const trigger = $derived(rule.trigger)}
              <div class="row">
                <select
                  aria-label="Property that is changed"
                  value={named(trigger.property)?.name ?? trigger.property}
                  onchange={(event) => {
                    const next = named(event.currentTarget.value)!;
                    edit((rule) => (rule.trigger = { on: "set", property: next.name, value: startValue(next) }));
                  }}
                >
                  {#each properties as one (one.name)}<option value={one.name}>{one.name}</option>{/each}
                  {#if !named(trigger.property)}<option value={trigger.property}>{trigger.property}</option>{/if}
                </select>
                {@render value(named(trigger.property), trigger.value, "Value it is changed to", (next) => edit((rule) => rule.trigger.on === "set" && (rule.trigger.value = next)), "Choose…")}
              </div>
            {/if}

            <h3>Then set</h3>
            <ul>
              {#each rule.set as one, index (index)}
                <li class="row">
                  <select
                    aria-label="Property to set"
                    value={named(one.name)?.name ?? one.name}
                    onchange={(event) => {
                      const next = named(event.currentTarget.value)!;
                      edit((rule) => (rule.set[index] = { name: next.name, value: startValue(next) }));
                    }}
                  >
                    {#each properties.filter((other) => sameName(one.name, other.name) || unused.includes(other)) as other (other.name)}<option value={other.name}>{other.name}</option>{/each}
                    {#if !named(one.name)}<option value={one.name}>{one.name}</option>{/if}
                  </select>
                  {@render value(named(one.name), one.value, `Value of ${one.name}`, (next) => edit((rule) => (rule.set[index]!.value = next)), "(remove it)")}
                  <button class="round" aria-label="Do not set {one.name}" title="Remove" onclick={() => edit((rule) => void rule.set.splice(index, 1))}>{@html icons.dismiss}</button>
                </li>
              {/each}
            </ul>
            <button disabled={!unused.length} onclick={() => edit((rule) => void rule.set.push({ name: unused[0]!.name, value: startValue(unused[0]!) }))}>Set another property</button>
            <div><button class="quiet" onclick={() => store.edit((rules) => void rules.splice(at, 1))}>Delete rule</button></div>
          </section>
        {/if}
      </div>
    {/if}
    {#if $draft.status === "ready" && $draft.error}<p class="problem" role="alert">{@html icons.warning}<span>{$draft.error}</span></p>{/if}
    <div class="actions">
      <span class="note" role="status">{$draft.dirty ? "Not saved. Your changes are kept until you save or discard them." : ""}</span>
      {#if $draft.dirty}<button class="action" onclick={() => void store.discard()}>Discard changes</button>{/if}
      <button class="action primary" disabled={!$draft.dirty || $draft.unreadable} onclick={() => void store.save()}>Save</button>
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
  h3 { margin: var(--md) 0 0; font: 600 16px var(--font-ui); }
  ul { margin: 0; padding: 0; list-style: none; }
  label { display: flex; flex-direction: column; gap: var(--xs); margin: var(--sm) 0; color: var(--muted); }
  input, select { color: var(--text); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); margin: var(--sm) 0; }
  .row > input, .row > select { flex: 1 1 0; width: auto; min-width: 96px; }
  .round { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; color: var(--muted); }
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
    input, select, button { min-height: 44px; }
    .round { width: 44px; height: 44px; }
  }
</style>
