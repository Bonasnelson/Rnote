<!-- Every task of the folder, by when it is due. Each change writes only that line of its note. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Priority } from "../../../contract/types/Priority";
  import type { Task } from "../../../contract/types/Task";
  import type { TaskChange } from "../../../contract/types/TaskChange";
  import type { TaskRef } from "../../../contract/types/TaskRef";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { icons } from "../theme/icons";
  import { today } from "../views/logic";
  import { groups, priorities } from "./logic";

  let { engine, onchange, onopen, onclose }: {
    engine: Engine;
    /** Null when written, else why not. */
    onchange: (task: TaskRef, change: TaskChange) => Promise<string | null>;
    onopen: (path: string, line: number) => void;
    onclose: () => void;
  } = $props();

  const lists = [["inbox", "Inbox"], ["today", "Today"], ["upcoming", "Upcoming"], ["done", "Done"]] as const;
  const empty = {
    inbox: "No tasks without a date. A task is a line such as “- [ ] call the bank” in a note.",
    today: "Nothing is due today.",
    upcoming: "Nothing is planned later.",
    done: "Nothing is finished yet.",
  };
  // shortcut: a long list shows its first 200; add paging if folders grow past that.
  const MOST = 200;

  let tasks = $state.raw<Task[]>();
  let list = $state<(typeof lists)[number][0]>("today");
  let edited = $state("");
  /** One task alone on screen. */
  let alone = $state("");
  let busy = $state(false);
  let problem = $state("");
  let gone = false;

  const found = $derived(tasks && groups(tasks, today()));
  const key = (task: Task) => `${task.path}:${task.line}`;
  const shown = $derived((alone ? tasks?.filter((task) => key(task) === alone) : found?.[list]) ?? []);
  const noteName = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");

  async function read() {
    try {
      const answer = await engine.call("tasks", {});
      if (gone) return;
      if (answer.state === "counting") return void setTimeout(read, 400);
      if (answer.state === "failed") return void (problem = `Can't read the tasks. ${answer.reason}`);
      tasks = answer.value;
    } catch (error) {
      problem = `Can't read the tasks. ${reason(error)}`;
    }
  }

  onMount(() => {
    void read();
    return () => void (gone = true);
  });

  async function change(task: Task, to: TaskChange) {
    if (busy) return;
    busy = true;
    problem = "";
    const failed = await onchange({ path: task.path, line: task.line, raw: task.raw }, to);
    // Read again either way: lines and waits may have moved.
    await read();
    problem = failed ?? problem;
    busy = false;
  }

  function due(task: Task, date: string) {
    if (date !== (task.due ?? "")) void change(task, { kind: "due", date: date || null });
  }

  function after(task: Task, others: Task[], value: string) {
    const other = others[Number(value)];
    void change(task, { kind: "after", other: value && other ? { path: other.path, line: other.line, raw: other.raw } : null });
  }
</script>

<Floating heading="Tasks" large {onclose}>
  {#snippet children(close)}
    <div class="body">
      <div class="lists" role="group" aria-label="Which tasks">
        {#if alone}<button class="action" onclick={() => (alone = "")}>Show all tasks</button>{/if}
        {#each alone ? [] : lists as [id, label] (id)}
          <button class="action" aria-pressed={list === id} onclick={() => (list = id)}>{label}{found ? ` ${found[id].length}` : ""}</button>
        {/each}
      </div>
      {#if problem}<p class="problem" role="alert">{@html icons.warning}<span>{problem}</span></p>{/if}
      <div class="rows">
        {#if !found}
          {#if problem}
            <button class="action" onclick={() => ((problem = ""), void read())}>Try again</button>
          {:else}
            <p class="none" role="status">Reading tasks…</p>
          {/if}
        {:else if !shown.length}
          <p class="none">{empty[list]}</p>
        {:else}
          <ul>
            {#each shown.slice(0, MOST) as task (key(task))}
              <li>
                <div class="row">
                  <label class="tick">
                    <input type="checkbox" aria-label={`Done: ${task.text}`} checked={task.done} onclick={(event) => (event.preventDefault(), void change(task, { kind: "done", done: !task.done }))} />
                  </label>
                  <button class="text" onclick={() => (close(), onopen(task.path, task.line))}>
                    <span class={{ done: task.done }}>{task.text || "(no text)"}</span>
                    <small>
                      {[
                        noteName(task.path),
                        task.done ? task.done_on && `done ${task.done_on}` : task.due && `due ${task.due}`,
                        task.scheduled && !task.done && `planned ${task.scheduled}`,
                        task.priority !== "normal" && `${task.priority} priority`,
                        task.repeat,
                        task.waiting.length > 0 && `waits for ${task.waiting.join(", ")}`,
                      ].filter(Boolean).join(" · ")}
                    </small>
                  </button>
                  {#if !alone}<button class="action" aria-label={`Focus on ${task.text}`} onclick={() => ((alone = key(task)), (edited = ""))}>Focus</button>{/if}
                  <button class="action" aria-expanded={edited === key(task)} aria-label={`Edit ${task.text}`} onclick={() => (edited = edited === key(task) ? "" : key(task))}>Edit</button>
                </div>
                {#if edited === key(task)}
                  {const others = $derived(tasks!.filter((one) => !one.done && key(one) !== key(task)))}
                  <fieldset aria-busy={busy}>
                    <!-- Written on leaving or Enter: a date being typed passes through other valid dates. -->
                    <label>Due <input type="date" value={task.due ?? ""} onblur={(event) => due(task, event.currentTarget.value)} onkeydown={(event) => event.key === "Enter" && due(task, event.currentTarget.value)} /></label>
                    <label>Priority
                      <select value={task.priority} onchange={(event) => void change(task, { kind: "priority", priority: event.currentTarget.value as Priority })}>
                        {#each priorities as priority (priority)}<option value={priority}>{priority}</option>{/each}
                      </select>
                    </label>
                    <label>Repeat <input value={task.repeat ?? ""} placeholder="every week" onchange={(event) => void change(task, { kind: "repeat", rule: event.currentTarget.value.trim() || null })} /></label>
                    <label>Waits for
                      <select onchange={(event) => after(task, others, event.currentTarget.value)}>
                        <option value="none" disabled selected>Choose a task…</option>
                        <option value="">Nothing</option>
                        {#each others as other, at (key(other))}<option value={at}>{other.text} ({noteName(other.path)})</option>{/each}
                      </select>
                    </label>
                  </fieldset>
                {/if}
              </li>
            {/each}
          </ul>
          {#if shown.length > MOST}<p class="none">{shown.length - MOST} more are not shown.</p>{/if}
        {/if}
      </div>
      <div class="actions"><button class="action" onclick={close}>Close</button></div>
    </div>
  {/snippet}
</Floating>

<style>
  .body { display: flex; flex: 1; flex-direction: column; gap: var(--sm); min-height: 0; }
  .lists { display: flex; flex-wrap: wrap; gap: var(--sm); }
  [aria-pressed="true"] { box-shadow: inset 0 0 0 2px var(--accent); }
  .rows { flex: 1; min-height: 0; overflow: auto; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { border-bottom: 1px solid var(--border); }
  .row { display: flex; align-items: center; gap: var(--sm); padding: var(--sm) 2px; }
  .tick { display: grid; flex: none; place-items: center; width: 32px; min-height: 32px; }
  .tick input { width: 18px; height: 18px; accent-color: var(--accent); }
  .text { display: flex; flex: 1; flex-direction: column; align-items: flex-start; min-width: 0; min-height: 44px; justify-content: center; background: none; text-align: left; overflow-wrap: anywhere; }
  .done { text-decoration: line-through; color: var(--muted); }
  small, .none { color: var(--muted); }
  fieldset { display: flex; flex-wrap: wrap; gap: var(--sm); margin: 0; padding: 0 0 var(--sm) 40px; border: 0; }
  fieldset label { display: flex; flex: 1 1 140px; flex-direction: column; gap: 4px; min-width: 0; font-size: 12px; color: var(--muted); }
  fieldset select, fieldset input { font-size: 14px; }
  .actions { display: flex; justify-content: flex-end; }
  @media (pointer: coarse) {
    button, fieldset input, fieldset select { min-height: 44px; }
    .tick { width: 44px; min-height: 44px; }
  }
</style>
