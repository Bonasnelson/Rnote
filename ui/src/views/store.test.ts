import { get } from "svelte/store";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { View } from "../../../contract/types/View";
import type { Engine } from "../engine/engine";
import { createFake } from "../engine/fake";
import { createSaver } from "../save/saver";
import { setCell } from "./cell";
import { createViews } from "./store";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const view = (name: string): View => ({
  name,
  layout: "table",
  query: { note_type: "task", filter: null, sort: [], group: null },
  columns: [],
  date: null,
  end: null,
});
const names = (views: View[]) => views.map((one) => one.name);

it("asks before saving over a change made elsewhere, and can keep either", async () => {
  const fake = createFake({});
  const mine = createViews(fake);
  const other = createViews(fake);
  await mine.load();
  await other.load();
  await other.change((views) => [...views, view("Theirs")]);

  expect(await mine.change((views) => [...views, view("Mine")])).toBeNull();
  expect(get(mine.state).conflict).toBe(true);
  expect(names((await fake.call("views", {})).views)).toEqual(["Theirs"]);

  await mine.keepMine();
  expect(get(mine.state).conflict).toBe(false);
  expect(names((await fake.call("views", {})).views)).toEqual(["Mine"]);

  await other.change((views) => [...views, view("Late")]);
  expect(get(other.state).conflict).toBe(true);
  await other.useTheirs();
  expect(get(other.state)).toMatchObject({ conflict: false, views: [{ name: "Mine" }] });
});

it("writes nothing while views.json cannot be read", async () => {
  const fake = createFake({});
  let writes = 0;
  const engine: Engine = {
    on: fake.on,
    async call(command, args) {
      if (command === "save_views") writes++;
      if (command !== "views") return fake.call(command, args);
      return { views: [], dashboards: [], version: "v", problem: "views.json is damaged" } as never;
    },
  };
  const store = createViews(engine);
  await store.load();
  expect(await store.change((views) => [...views, view("New")])).toBe("views.json is damaged");
  expect(writes).toBe(0);
});

it("says why a name was refused and keeps the views as they were", async () => {
  const fake = createFake({});
  const store = createViews(fake);
  await store.load();
  await store.change((views) => [...views, view("Open")]);
  expect(await store.change((views) => [...views, view("a/b")])).toBeTruthy();
  expect(names(get(store.state).views)).toEqual(["Open"]);
});

it("saves dashboards, and does not lose them to a change made elsewhere", async () => {
  const fake = createFake({});
  const mine = createViews(fake);
  const other = createViews(fake);
  await mine.load();
  expect(await mine.changeBoards(() => [{ name: "Home", widgets: [] }])).toBeNull();
  await other.load();
  expect(get(other.state).dashboards.map((one) => one.name)).toEqual(["Home"]);

  await other.change((views) => [...views, view("Theirs")]);
  await mine.changeBoards((all) => [...all, { name: "Week", widgets: [] }]);
  expect(get(mine.state).conflict).toBe(true);
  await mine.keepMine();
  expect((await fake.call("views", {})).dashboards.map((one) => one.name)).toEqual(["Home", "Week"]);
});

const task = "---\ntype: task\nstatus: to do\n---\nBody\n";

async function openTask() {
  const fake = createFake({ "Task.md": task });
  const saver = createSaver(fake, { changed: () => {} });
  saver.opened(await fake.call("read_note", { path: "Task.md" }));
  const shown: string[] = [];
  const reread = async (at: string, before: string) => void shown.push(at, before);
  const disk = async () => (await fake.call("read_note", { path: "Task.md" })).text;
  return { fake, saver, shown, reread, disk };
}

it("keeps both what was typed and the value set in a cell", async () => {
  const { fake, saver, shown, reread, disk } = await openTask();
  saver.edited("Task.md", `${task}typed\n`);
  expect(await setCell(fake, saver, "Task.md", "status", "doing", reread)).toBeNull();
  expect(await disk()).toBe("---\ntype: task\nstatus: doing\n---\nBody\ntyped\n");
  expect(shown).toEqual(["Task.md", `${task}typed\n`]);
});

it("leaves the file alone when the value does not fit", async () => {
  const { fake, saver, reread, disk } = await openTask();
  expect(await setCell(fake, saver, "Task.md", "status", "later", reread)).toContain("status");
  expect(await disk()).toBe(task);
});

it("does not write a cell over a note whose typing could not be saved", async () => {
  const { fake, saver, reread, disk } = await openTask();
  const engine: Engine = {
    on: fake.on,
    async call(command, args) {
      if (command === "save_note") throw { kind: "disk_full" };
      return fake.call(command, args);
    },
  };
  const stuck = createSaver(engine, { changed: () => {} });
  stuck.opened(await fake.call("read_note", { path: "Task.md" }));
  stuck.edited("Task.md", `${task}typed\n`);
  expect(await setCell(engine, stuck, "Task.md", "status", "doing", reread)).toBeTruthy();
  expect(await disk()).toBe(task);
  saver.close();
  stuck.close();
});
