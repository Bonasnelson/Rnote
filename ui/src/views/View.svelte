<!-- One saved view in its layout, with the properties of its notes editable. On a dashboard, a widget of it. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Filter } from "../../../contract/types/Filter";
  import type { NoteType } from "../../../contract/types/NoteType";
  import type { Op } from "../../../contract/types/Op";
  import type { PropertyDef } from "../../../contract/types/PropertyDef";
  import type { QueryResult } from "../../../contract/types/QueryResult";
  import type { Record as Row } from "../../../contract/types/Record";
  import type { View } from "../../../contract/types/View";
  import type { WidgetKind } from "../../../contract/types/WidgetKind";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import { title } from "../files/tree";
  import { icons } from "../theme/icons";
  import { fromFilter, leads, nextSort, shownColumns, today, toFilter, written, type Condition, type Match } from "./logic";
  import Calendar from "./Calendar.svelte";
  import Cards from "./Cards.svelte";
  import NewRecord from "./NewRecord.svelte";
  import RelationPicker from "./RelationPicker.svelte";
  import type { ViewStore } from "./store";
  import Timeline from "./Timeline.svelte";

  let { engine, store, name, typesVersion, widget, onopen, onset, ondelete }: {
    engine: Engine;
    store: ViewStore;
    name: string;
    /** Changes when the note types are saved here, to read the rows again. */
    typesVersion: string;
    /** Set on a dashboard: the rows in the layout, their number, or a chart of the groups. */
    widget?: WidgetKind;
    onopen: (path: string) => void;
    /** Writes one property of a note. Null when written, else why not. */
    onset: (path: string, property: string, value: string | null) => Promise<string | null>;
    ondelete?: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  const views = store.state;
  const view = $derived($views.views.find((one) => one.name === name));

  let types = $state.raw<NoteType[]>([]);
  let result = $state.raw<QueryResult>();
  /** Why the query gave no rows. */
  let failure = $state("");
  let counting = $state(false);
  let limit = $state(200);
  let added = $state("");
  let adding = $state(false);
  /** The cell that could not be written. */
  let refused = $state.raw<{ path: string; property: string; text: string }>();

  let turn = 0;
  let later: ReturnType<typeof setTimeout> | undefined;
  let gone = false;
  async function refresh() {
    clearTimeout(later);
    // A cell left by closing the view is still written, and lands here afterwards.
    if (gone) return;
    const asked = view;
    const at = ++turn;
    if (!asked) return;
    try {
      const [list, answer] = await Promise.all([engine.call("note_types", {}), engine.call("query", { query: asked.query, today: today() })]);
      if (at !== turn) return;
      types = list.types;
      counting = answer.state === "counting";
      failure = answer.state === "failed" ? answer.reason : (list.problem ?? "");
      if (answer.state === "ready") result = answer.value;
      else if (answer.state === "counting") soon(500);
    } catch (error) {
      if (at !== turn) return;
      result = undefined;
      counting = false;
      failure = reason(error);
    }
  }
  function soon(delay = 200) {
    clearTimeout(later);
    later = setTimeout(() => void refresh(), delay);
  }
  $effect(() => {
    void view;
    void typesVersion;
    untrack(() => void refresh());
  });
  onMount(() => {
    void store.load();
    const stop = [engine.on("note_changed", () => soon()), engine.on("note_removed", () => soon()), engine.on("list_changed", () => soon())];
    return () => {
      clearTimeout(later);
      gone = true;
      turn++;
      stop.forEach((off) => off());
    };
  });
  const kind = $derived(result?.note_type);
  const columns = $derived(kind && view ? shownColumns(kind.properties, view.columns) : []);
  const computed = (p: PropertyDef) => p.kind === "rollup" || p.kind === "formula";
  /** The relations of other types that lead to these records, each a column of its own. */
  const incoming = $derived([...new Set(result?.rows.flatMap((row) => row.links.map((link) => link.name)).filter((name) => name.includes(".")) ?? [])]);
  const linked = (row: Row, name: string) => row.links.find((link) => link.name === name)?.paths ?? [];
  /** What a relation says that leads to no note of its type. */
  const lost = (row: Row, property: string) =>
    written(valueOf(row, property)?.value ?? "").filter((one) => !linked(row, property).some((path) => leads(one.name, path)));
  let picking = $state.raw<{ row: Row; property: PropertyDef }>();

  /** The rows to draw, by group, cut off at `limit`. */
  const sections = $derived.by(() => {
    if (!result) return [];
    const byPath = new Map(result.rows.map((row) => [row.path, row]));
    const all = view?.query.group
      ? result.groups.map((group) => ({ key: group.value, label: group.value || "No value", rows: group.paths.flatMap((path) => byPath.get(path) ?? []) }))
      : [{ key: "", label: null as string | null, rows: result.rows }];
    let room = limit;
    return all.map(({ key, label, rows }) => {
      const shown = rows.slice(0, Math.max(room, 0));
      room -= rows.length;
      return { key, label, count: rows.length, rows: shown };
    });
  });
  const total = $derived(sections.reduce((sum, section) => sum + section.count, 0));

  function change(query: Partial<View["query"]>) {
    void store.change((all) => all.map((one) => (one.name === name ? { ...one, query: { ...one.query, ...query } } : one)));
  }
  const sortOf = (property: string) => {
    const first = view?.query.sort[0];
    return first?.property !== property ? undefined : first.descending ? ("descending" as const) : ("ascending" as const);
  };

  // The filter being edited: a condition without its value is here but not yet in the view.
  let filtering = $state(false);
  let match = $state<Match>("all");
  let conditions = $state<Condition[]>([]);
  const flat = $derived(view ? fromFilter(view.query.filter) : null);
  const conditionCount = $derived(flat ? flat.rows.length : 1);
  function openFilter() {
    filtering = !filtering;
    if (!filtering) return;
    match = flat?.match ?? "all";
    conditions = flat?.rows.map((row) => ({ ...row })) ?? [];
  }
  function writeFilter() {
    const filter: Filter | null = toFilter(match, conditions.filter((row) => row.op === "empty" || row.value !== "").map((row) => ({ ...row })));
    change({ filter });
  }
  const ops: [Op, string][] = [["equals", "is"], ["contains", "contains"], ["less", "is less than"], ["at_most", "is at most"], ["greater", "is more than"], ["at_least", "is at least"], ["empty", "is empty"]];
  const fields = $derived([...new Set(["name", ...(kind?.properties.map((p) => p.name) ?? [])])]);
  const choices = (property: string) => {
    const found = kind?.properties.find((p) => p.name === property);
    if (found?.kind === "checkbox") return ["true", "false"];
    return found?.kind === "status" || found?.kind === "select" ? found.options : null;
  };

  const valueOf = (row: Row, property: string) => row.values.find((v) => v.name === property);

  const layouts: [View["layout"], string][] = [["table", "Table"], ["kanban", "Board"], ["calendar", "Calendar"], ["timeline", "Timeline"], ["gallery", "Gallery"]];
  const dates = $derived(kind?.properties.filter((p) => p.kind === "date").map((p) => p.name) ?? []);
  const dated = $derived(view?.layout === "calendar" || view?.layout === "timeline");
  const grouping = $derived(kind?.properties.find((p) => p.name === view?.query.group));
  /** A card can be moved only where moving it can be written. */
  const movable = $derived(!!grouping && !computed(grouping) && grouping.kind !== "relation");
  function shape(changes: Partial<View>) {
    void store.change((all) => all.map((one) => (one.name === name ? { ...one, ...changes } : one)));
  }
  /** A board needs a grouping and a calendar a date, so the obvious one is taken. */
  function showAs(layout: View["layout"]) {
    if (!view) return;
    const changes: Partial<View> = { layout };
    if (layout === "kanban" && !view.query.group) {
      const status = kind?.properties.find((p) => p.kind === "status") ?? kind?.properties.find((p) => p.kind === "select");
      if (status) changes.query = { ...view.query, group: status.name };
    }
    if ((layout === "calendar" || layout === "timeline") && !view.date && dates.length) {
      changes.date = dates[0]!;
      if (layout === "timeline") changes.end = dates[1] ?? null;
    }
    shape(changes);
  }
  const biggest = $derived(Math.max(1, ...sections.map((section) => section.count)));

  // One write at a time, in the order the cells were left.
  let writes: Promise<unknown> = Promise.resolve();
  function write(path: string, property: string, value: string | null) {
    writes = writes.then(async () => {
      const failed = await onset(path, property, value);
      if (failed) refused = { path, property, text: failed };
      else if (refused?.path === path && refused.property === property) refused = undefined;
      await refresh();
    });
  }
  /** Enter or leaving the field writes it; Escape puts back what was there. */
  function leave(input: HTMLInputElement, row: Row, property: string) {
    const was = valueOf(row, property)?.value ?? "";
    if (input.value !== was) write(row.path, property, input.value.trim() || null);
  }
  function key(event: KeyboardEvent, row: Row, property: string) {
    const input = event.currentTarget as HTMLInputElement;
    if (event.key === "Enter") leave(input, row, property);
    else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      input.value = valueOf(row, property)?.value ?? "";
      if (refused?.path === row.path && refused.property === property) refused = undefined;
    }
  }
</script>

<svelte:window onfocus={() => soon(0)} />

<div class={["view", { widget }]}>
  {#if !widget}<h1 title={name}>{name}</h1>{/if}

  {#if $views.problem}
    <p class="problem" role="alert">{@html icons.warning}<span>The saved views cannot be read, so nothing is changed: {$views.problem}</span></p>
  {:else if $views.status === "failed"}
    <p class="problem" role="alert">{@html icons.warning}<span>{$views.error}</span></p>
  {:else if !view}
    <p class="note">{$views.status === "loading" ? "Opening…" : `There is no view named “${name}”. ${widget ? "Remove this widget." : "Close this tab."}`}</p>
  {:else}
    {#if $views.conflict && !widget}
      <div class="bar" role="alert">
        {@html icons.warning}<span>The saved views were changed outside RNotes.</span>
        <button class="action" onclick={() => void store.useTheirs()}>Use theirs</button>
        <button class="action" onclick={() => void store.keepMine()}>Keep mine</button>
      </div>
    {/if}
    {#if !widget}
    <div class="tools">
      <span class="type">{view.query.note_type}</span>
      <button aria-expanded={filtering} onclick={openFilter}>Filter{conditionCount ? ` (${conditionCount})` : ""}</button>
      <label>
        Show as
        <select value={view.layout} onchange={(event) => showAs(event.currentTarget.value as View["layout"])}>
          {#each layouts as [layout, label] (layout)}<option value={layout}>{label}</option>{/each}
        </select>
      </label>
      {#if dated}
        <label>
          {view.layout === "timeline" ? "From" : "By"}
          <select value={view.date ?? ""} onchange={(event) => shape({ date: event.currentTarget.value || null })}>
            <option value="">Choose a date…</option>
            {#each dates as date (date)}<option value={date}>{date}</option>{/each}
          </select>
        </label>
        {#if view.layout === "timeline"}
          <label>
            To
            <select value={view.end ?? ""} onchange={(event) => shape({ end: event.currentTarget.value || null })}>
              <option value="">Nothing</option>
              {#each dates as date (date)}<option value={date}>{date}</option>{/each}
            </select>
          </label>
        {/if}
      {:else}
      <label>
        Group by
        <select value={view.query.group ?? ""} onchange={(event) => change({ group: event.currentTarget.value || null })}>
          <option value="">Nothing</option>
          {#each kind?.properties ?? [] as property (property.name)}
            <option value={property.name}>{property.name}</option>
          {/each}
        </select>
      </label>
      {/if}
      <span class="space"></span>
      <button class="quiet" onclick={() => ondelete?.()}>Delete view</button>
      <button class="action primary" disabled={!kind} onclick={() => (adding = true)}>New record</button>
    </div>

    {/if}

    {#if filtering}
      <div class="filter" role="group" aria-label="Filter">
        {#if !flat}
          <p class="note">This view has a filter made outside this screen. It is used, but cannot be changed here.</p>
        {:else}
          {#if conditions.length > 1}
            <label class="match">
              Show notes that match
              <select bind:value={match} onchange={writeFilter}>
                <option value="all">all of these</option>
                <option value="any">any of these</option>
              </select>
            </label>
          {/if}
          {#each conditions as condition, index (index)}
            <div class="condition">
              <select aria-label="Property" bind:value={condition.property} onchange={() => ((condition.value = ""), writeFilter())}>
                {#each fields as field (field)}<option value={field}>{field}</option>{/each}
              </select>
              <select aria-label="Comparison" bind:value={condition.op} onchange={writeFilter}>
                {#each ops as [op, label] (op)}<option value={op}>{label}</option>{/each}
              </select>
              {#if condition.op !== "empty"}
                {#if condition.op === "equals" && choices(condition.property)}
                  <select aria-label="Value" bind:value={condition.value} onchange={writeFilter}>
                    <option value="">Choose…</option>
                    {#each choices(condition.property)! as choice (choice)}<option value={choice}>{choice}</option>{/each}
                  </select>
                {:else}
                  <input type="text" aria-label="Value" bind:value={condition.value} onchange={writeFilter} />
                {/if}
              {/if}
              <button class="round" aria-label="Remove condition" title="Remove condition" onclick={() => (conditions.splice(index, 1), writeFilter())}>{@html icons.dismiss}</button>
            </div>
          {/each}
          <button onclick={() => conditions.push({ property: fields[0], op: "equals", value: "" })}>Add condition</button>
        {/if}
      </div>
    {/if}

    {#if failure}<p class="problem" role="alert">{@html icons.warning}<span>{failure}</span></p>{/if}
    {#if $views.error}<p class="problem" role="alert">{@html icons.warning}<span>{$views.error}</span></p>{/if}
    {#if refused}
      <p class="problem" role="alert">{@html icons.warning}<span>{title(refused.path)}, {refused.property}: {refused.text}</span></p>
    {/if}
    <p class="note added" role="status">{added}</p>

    {#if counting && !result}
      <p class="note">Still reading the notes…</p>
    {:else if result && kind}
      <div class="scroll">
        {#if widget === "count"}
          <p class="count">{total} <span>{total === 1 ? "note" : "notes"}</span></p>
        {:else if widget === "chart"}
          {#if view.query.group}
            <ul class="chart">
              {#each sections as section (section.key)}
                <li><span>{section.label}</span> <span class="track"><span class="fill" style:width="{(section.count / biggest) * 100}%"></span></span> <span>{section.count}</span></li>
              {/each}
            </ul>
          {:else}
            <p class="note">Pick “Group by” in the view “{name}” to chart it.</p>
          {/if}
        {:else if view.layout === "kanban" && !view.query.group}
          <p class="note">A board needs columns: pick a property in “Group by”.</p>
        {:else if view.layout === "kanban" || view.layout === "gallery"}
          <Cards {sections} {columns} board={view.layout === "kanban"} {movable} {onopen} onmove={(path, value) => write(path, view.query.group!, value)} />
        {:else if dated && !(view.date && dates.includes(view.date))}
          <p class="note">{dates.length ? "Pick the date property to place the notes by." : `The type ${kind.name} has no date property. Add one in “Note types”.`}</p>
        {:else if view.layout === "calendar"}
          <Calendar {engine} rows={result.rows} property={view.date!} {onopen} onwrite={write} />
        {:else if view.layout === "timeline"}
          <Timeline rows={result.rows.slice(0, limit)} property={view.date!} end={view.end} {onopen} onwrite={write} />
        {:else}
        <table>
          <thead>
            <tr>
              <!-- Keyed by place: a type may have a property called "name" too. -->
              {#each [{ name: "name" }, ...columns] as column, index (index)}
                <th aria-sort={sortOf(column.name) ?? "none"}>
                  <button onclick={() => change({ sort: nextSort(view.query.sort, column.name) })}>
                    {column.name === "name" ? "Name" : column.name}
                    {#if sortOf(column.name)}{@html sortOf(column.name) === "ascending" ? icons.chevronUp : icons.chevronDown}{/if}
                  </button>
                </th>
              {/each}
              {#each incoming as name (name)}
                <th class="plain">{name.split(".")[0]} · {name.split(".")[1]}</th>
              {/each}
            </tr>
          </thead>
          {#each sections as section (section.key)}
            <tbody>
              {#if section.label !== null}
                <tr class="group"><th colspan={columns.length + 1 + incoming.length} scope="rowgroup">{section.label} <span>{section.count}</span></th></tr>
              {/if}
              {#each section.rows as row (row.path)}
                <tr>
                  <th scope="row"><button class="open" title={row.path} onclick={() => onopen(row.path)}>{title(row.path)}</button>
                    {#if row.blocked_by.length}<span class="mark">{@html icons.warning} Blocked by {row.blocked_by.map((path) => title(path)).join(", ")}</span>{/if}
                    {#if row.cycle}<span class="mark">{@html icons.warning} Depends on itself</span>{/if}
                  </th>
                  {#each columns as column (column.name)}
                    {const cell = $derived(valueOf(row, column.name))}
                    {const label = $derived(`${column.name} of ${title(row.path)}`)}
                    {const wrong = $derived(refused?.path === row.path && refused.property === column.name)}
                    <td>
                      {#if computed(column)}
                        <span class="fixed">{cell?.value ?? (cell && !cell.valid ? "Cannot be worked out" : "")}</span>
                      {:else if column.kind === "relation"}
                        <span class="links">
                          {#each linked(row, column.name) as path (path)}<button class="link" title={path} onclick={() => onopen(path)}>{title(path)}</button>{/each}
                          {#each lost(row, column.name) as one, i (i)}<span class="fixed" title="Leads to no {column.target} note">{one.name}</span>{/each}
                          <button class="edit" aria-label="Change {label}" title="Change links" onclick={() => (picking = { row, property: column })}>{@html icons.rename}</button>
                        </span>
                      {:else if column.kind === "checkbox"}
                        <input type="checkbox" aria-label={label} checked={cell?.value === "true"} onchange={(event) => write(row.path, column.name, String(event.currentTarget.checked))} />
                      {:else if column.kind === "status" || column.kind === "select"}
                        <select aria-label={label} aria-invalid={wrong || cell?.valid === false || undefined} value={cell?.value ?? ""} onchange={(event) => write(row.path, column.name, event.currentTarget.value || null)}>
                          <option value=""></option>
                          {#each column.options as option (option)}<option value={option}>{option}</option>{/each}
                          {#if cell?.value && !column.options.includes(cell.value)}<option value={cell.value}>{cell.value}</option>{/if}
                        </select>
                      {:else}
                        <input
                          type={column.kind === "date" && cell?.valid !== false ? "date" : "text"}
                          inputmode={column.kind === "number" ? "decimal" : column.kind === "url" ? "url" : undefined}
                          aria-label={label}
                          aria-invalid={wrong || cell?.valid === false || undefined}
                          spellcheck="false"
                          value={cell?.value ?? ""}
                          onblur={(event) => leave(event.currentTarget, row, column.name)}
                          onkeydown={(event) => key(event, row, column.name)}
                        />
                      {/if}
                    </td>
                  {/each}
                  {#each incoming as name (name)}
                    <td><span class="links">{#each linked(row, name) as path (path)}<button class="link" title={path} onclick={() => onopen(path)}>{title(path)}</button>{/each}</span></td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          {/each}
        </table>
        {/if}
        {#if total === 0 && widget !== "count"}
          <p class="note">{view.query.filter ? "No note matches the filter." : `There are no ${kind.name} notes yet. Use “New record” to add one.`}</p>
        {:else if total > limit && widget !== "count" && widget !== "chart" && view.layout !== "calendar"}
          <button class="action more" onclick={() => (limit += 200)}>Show more ({total - limit} left)</button>
        {/if}
      </div>
    {/if}
  {/if}
</div>

{#if picking}
  <RelationPicker
    {engine}
    heading="{picking.property.name} of {title(picking.row.path)}"
    target={picking.property.target ?? ""}
    value={valueOf(picking.row, picking.property.name)?.value ?? ""}
    onpick={(value) => write(picking!.row.path, picking!.property.name, value)}
    onclose={() => (picking = undefined)}
  />
{/if}

{#if adding && kind}
  <NewRecord
    {engine}
    {kind}
    onadded={(path) => {
      added = `Added “${title(path)}”.`;
      soon(0);
    }}
    onclose={() => (adding = false)}
  />
{/if}

<style>
  .view { display: flex; flex-direction: column; position: absolute; inset: 0; padding: var(--md) var(--lg) 0; }
  h1 { flex: none; margin: 0 0 var(--sm); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; font: 700 36px/1.2 var(--font-ui); letter-spacing: -0.02em; }
  .tools, .condition, .bar, .match { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sm); }
  .tools { flex: none; padding-bottom: var(--sm); }
  .tools button:not(.action) { height: 36px; }
  .tools label { display: flex; align-items: center; gap: var(--sm); color: var(--muted); white-space: nowrap; }
  .type { color: var(--muted); }
  .view.widget { position: static; max-height: 420px; padding: 0; }
  .widget .scroll { padding: 0; }
  .count { margin: 0; font: 700 48px/1.2 var(--font-ui); }
  .count span { color: var(--muted); font: 500 14px var(--font-ui); }
  .chart { margin: 0; padding: 0; list-style: none; }
  .chart li { display: grid; grid-template-columns: minmax(64px, 30%) 1fr 3ch; align-items: center; gap: var(--sm); min-height: 28px; }
  .chart li > span:first-child { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; color: var(--muted); }
  .track { display: block; }
  .fill { display: block; height: 12px; border-radius: 0 4px 4px 0; background: var(--fill); }
  .space { flex: 1; }
  .quiet { background: transparent; color: var(--muted); }
  .filter { display: flex; flex: none; flex-direction: column; align-items: flex-start; gap: var(--sm); max-height: 40%; overflow-y: auto; padding: var(--xs) 0 var(--md); }
  .filter select, .filter input, .tools select { width: auto; min-width: 0; max-width: 100%; }
  .round { display: grid; place-items: center; width: 32px; height: 32px; padding: 0; border-radius: 50%; background: transparent; color: var(--muted); }
  .round :global(svg) { width: 16px; height: 16px; fill: currentColor; }
  .bar { flex: none; padding: var(--sm) 0; }
  .bar :global(svg) { width: 16px; height: 16px; fill: var(--error); }
  .problem { flex: none; margin: 0 0 var(--sm); }
  .note { margin: var(--md) 0; color: var(--muted); }
  .added { margin: 0; }
  .added:not(:empty) { margin-bottom: var(--sm); }

  .scroll { flex: 1; min-height: 0; overflow: auto; padding-bottom: var(--lg); }
  table { width: 100%; border-collapse: collapse; text-align: left; }
  th, td { height: 36px; padding: 0 var(--xs); border-bottom: 1px solid var(--border); font-weight: inherit; text-align: left; }
  thead th { position: sticky; top: 0; z-index: 1; background: var(--surface); white-space: nowrap; }
  thead button { display: flex; align-items: center; gap: var(--xs); padding: 0 var(--sm); background: transparent; color: var(--muted); font-size: 12px; }
  thead :global(svg) { width: 12px; height: 12px; fill: currentColor; }
  tbody tr:not(.group):hover { background: var(--panel); }
  .group th { padding: var(--md) var(--sm) var(--xs); font-weight: 650; }
  .group span { color: var(--muted); font-weight: 500; }
  .open { display: block; max-width: 280px; overflow: hidden; background: transparent; white-space: nowrap; text-overflow: ellipsis; text-align: left; font-weight: 600; cursor: pointer; }
  td input:not([type="checkbox"]), td select { min-width: 120px; height: 32px; padding: 0 var(--sm); border-color: transparent; background: transparent; }
  td input:not([type="checkbox"]):hover, td select:hover { border-color: var(--border); }
  td input:focus, td select:focus { border-color: var(--edge); background: var(--panel); }
  td [aria-invalid] { border-color: var(--error) !important; }
  td input[type="checkbox"] { width: 16px; height: 16px; margin: 0 var(--sm); accent-color: var(--accent); }
  .fixed { padding: 0 var(--sm); color: var(--muted); overflow-wrap: anywhere; }
  .more { margin-top: var(--md); }
  .plain { padding: 0 var(--sm); color: var(--muted); font-size: 12px; }
  .mark { display: flex; align-items: center; gap: var(--xs); padding: 0 var(--sm) var(--xs); color: var(--muted); font-size: 12px; }
  .mark :global(svg) { width: 12px; height: 12px; fill: var(--error); }
  .links { display: flex; flex-wrap: wrap; align-items: center; gap: var(--xs); }
  .link { max-width: 200px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .edit { display: grid; place-items: center; width: 28px; padding: 0; background: transparent; color: var(--muted); }
  .edit :global(svg) { width: 14px; height: 14px; fill: currentColor; }
  @media (pointer: coarse) {
    th, td { height: 44px; }
    td input:not([type="checkbox"]), td select, .open, .tools button, .filter button, .filter select, .filter input, .link, .edit { min-height: 44px; }
    .edit { width: 44px; }
    td input[type="checkbox"] { width: 24px; height: 24px; }
    .round { width: 44px; height: 44px; }
  }
</style>
