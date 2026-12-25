<!-- The notes of type "project", and the tasks of one: from its note and the notes linking to it. -->
<script lang="ts">
  import { onMount } from "svelte";
  import type { Record } from "../../../contract/types/Record";
  import type { Task } from "../../../contract/types/Task";
  import type { Engine } from "../engine/engine";
  import { reason } from "../files/problems";
  import Floating from "../theme/Floating.svelte";
  import { today } from "../views/logic";
  import { ready } from "./logic";
  import "./plan.css";

  let { engine, onopen, onclose }: { engine: Engine; onopen: (path: string) => void; onclose: () => void } = $props();

  let projects = $state.raw<Record[]>();
  let chosen = $state("");
  let tasks = $state.raw<Task[]>();
  let problem = $state("");

  const name = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");
  const value = (note: Record, property: string) => note.values.find((one) => one.name === property)?.value ?? "";

  onMount(() => {
    ready(() => engine.call("query", { query: { note_type: "project", filter: null, sort: [], group: null }, today: today() })).then(
      (found) => (projects = found.rows),
      (error) => (problem = `Can't read the projects. ${reason(error)}`),
    );
  });

  async function choose(path: string) {
    chosen = path;
    tasks = undefined;
    problem = "";
    try {
      const [all, links] = await Promise.all([ready(() => engine.call("tasks", {})), ready(() => engine.call("backlinks", { path }))]);
      const from = new Set([path, ...links.map((link) => link.path)]);
      if (chosen === path) tasks = all.filter((task) => from.has(task.path));
    } catch (error) {
      problem = `Can't read the tasks. ${reason(error)}`;
    }
  }
</script>

<Floating heading="Projects" large {onclose}>
  {#snippet children(close)}
    <div class="plan">
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
      <div class="rows">
        {#if projects}
          <ul>
            {#each projects as project (project.path)}
              <li>
                <button class="open" aria-expanded={chosen === project.path} onclick={() => void (chosen === project.path ? (chosen = "") : choose(project.path))}>
                  {name(project.path)} <small>{[value(project, "status"), value(project, "due") && `due ${value(project, "due")}`].filter(Boolean).join(", ")}</small>
                </button>
                <button class="action" aria-label={`Open ${name(project.path)}`} onclick={() => (close(), onopen(project.path))}>Open</button>
              </li>
              {#if chosen === project.path}
                {#if tasks}
                  {#each [["Open tasks", false], ["Done tasks", true]] as const as [heading, done] (heading)}
                    <li><h3>{heading}</h3></li>
                    {#each tasks.filter((task) => task.done === done) as task (`${task.path}:${task.line}`)}
                      <li><button class="open" onclick={() => (close(), onopen(task.path))}>{task.text} <small>{name(task.path)}{task.due ? `, due ${task.due}` : ""}</small></button></li>
                    {:else}
                      <li class="none">None.</li>
                    {/each}
                  {/each}
                {:else if !problem}
                  <li class="none" role="status">Reading tasks…</li>
                {/if}
              {/if}
            {:else}
              <li class="none">No project yet. Give a note the line “type: project” in its front matter.</li>
            {/each}
          </ul>
        {:else if !problem}
          <p class="none" role="status">Reading the projects…</p>
        {/if}
      </div>
      <div class="actions"><button class="action" onclick={close}>Close</button></div>
    </div>
  {/snippet}
</Floating>
