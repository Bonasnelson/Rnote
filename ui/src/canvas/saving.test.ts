import { get } from "svelte/store";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Engine } from "../engine/engine";
import { createFake } from "../engine/fake";
import * as board from "./board";
import { createSheet } from "./saving";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const wait = (ms: number) => vi.advanceTimersByTimeAsync(ms);
const card = (x: number) => `{"nodes":[{"id":"a","type":"text","x":${x},"y":0,"width":200,"height":100,"text":"hi"}],"edges":[]}`;

/** A board with one card on the fake engine, opened. Saves can be held back to act while one is under way. */
async function setup() {
  const fake = createFake({});
  const made = await fake.call("create_canvas", { path: "Plan.canvas" });
  await fake.call("save_canvas", { path: "Plan.canvas", text: card(0), baseVersion: made.version });
  const calls: string[] = [];
  let gate: Promise<void> | undefined;
  const engine: Engine = {
    on: fake.on,
    async call(command, args) {
      if (command === "save_canvas") {
        calls.push((args as { text: string }).text);
        await gate;
      }
      return fake.call(command, args);
    },
  };
  const sheet = createSheet(engine, "Plan.canvas");
  await sheet.load();
  const state = () => get(sheet.state);
  const x = (text: string) => board.cards(board.parse(text)!)[0]?.x;
  return {
    fake,
    engine,
    sheet,
    state,
    calls,
    disk: async (path = "Plan.canvas") => x((await fake.call("read_canvas", { path })).text),
    shown: () => board.cards(state().board)[0]?.x,
    move: (to: number, merge?: string) => sheet.change(board.patch(state().board, "a", { x: to }), merge),
    /** Another program writes the file. */
    async elsewhere(text: string) {
      const { version } = await fake.call("read_canvas", { path: "Plan.canvas" });
      await fake.call("save_canvas", { path: "Plan.canvas", text, baseVersion: version });
    },
    hold() {
      let release!: () => void;
      gate = new Promise((resolve) => (release = resolve));
      return async () => {
        gate = undefined;
        release();
        await wait(0);
      };
    },
  };
}

it("saves_each_change_at_once_and_one_at_a_time", async () => {
  const { move, hold, disk, calls, state } = await setup();
  const release = hold();
  move(10);
  await wait(0);
  move(20);
  move(30);
  await wait(0);
  expect(calls).toHaveLength(1);
  await release();
  expect(await disk()).toBe(30);
  expect(state()).toMatchObject({ saving: "saved", conflict: false });
});

it("waits_for_typing_to_pause", async () => {
  const { move, disk } = await setup();
  move(10, "text:a");
  await wait(499);
  expect(await disk()).toBe(0);
  await wait(1);
  expect(await disk()).toBe(10);
});

it("flush_writes_what_is_still_waiting", async () => {
  const { sheet, move, disk } = await setup();
  move(10, "text:a");
  await expect(sheet.flush()).resolves.toBe(true);
  expect(await disk()).toBe(10);
});

it("undo_steps_back_over_a_change_and_one_step_over_a_run_of_typing", async () => {
  const { sheet, move, shown, disk } = await setup();
  move(10);
  move(11, "text:a");
  move(12, "text:a");
  sheet.undo();
  expect(shown()).toBe(10);
  sheet.undo();
  expect(shown()).toBe(0);
  sheet.undo();
  expect(shown()).toBe(0);
  await wait(0);
  expect(await disk()).toBe(0);
});

it("never_overwrites_an_outside_change_by_itself", async () => {
  const { sheet, move, elsewhere, disk, state } = await setup();
  await elsewhere(card(99));
  move(10);
  await wait(0);
  expect(state()).toMatchObject({ conflict: true, saving: "failed" });
  await expect(sheet.flush()).resolves.toBe(false);
  expect(await disk()).toBe(99);
});

it("keep_mine_puts_theirs_in_a_copy", async () => {
  const { sheet, move, elsewhere, disk, state } = await setup();
  await elsewhere(card(99));
  move(10);
  await wait(0);
  await sheet.keepMine();
  expect(await disk()).toBe(10);
  expect(await disk("Plan (copy).canvas")).toBe(99);
  expect(state()).toMatchObject({ conflict: false, saving: "saved", copy: "Plan (copy).canvas" });
});

it("use_theirs_puts_mine_in_a_copy_that_no_other_file_has", async () => {
  const { fake, sheet, move, elsewhere, disk, shown, state } = await setup();
  await fake.call("create_canvas", { path: "Plan (copy).canvas" });
  await elsewhere(card(99));
  move(10);
  await wait(0);
  await sheet.useTheirs();
  expect(shown()).toBe(99);
  expect(await disk()).toBe(99);
  expect(await disk("Plan (copy 2).canvas")).toBe(10);
  expect(state()).toMatchObject({ conflict: false, saving: "saved", copy: "Plan (copy 2).canvas" });
});

it("leaves_a_file_that_is_not_a_canvas_alone", async () => {
  const { engine, calls } = await setup();
  const broken: Engine = {
    on: engine.on,
    call: async (command, args) =>
      command === "read_canvas" ? ({ path: "Plan.canvas", text: "not json", version: "1", readOnly: null } as never) : engine.call(command, args),
  };
  const sheet = createSheet(broken, "Plan.canvas");
  await sheet.load();
  expect(get(sheet.state).status).toBe("broken");
  sheet.change(board.parse(card(5))!);
  await expect(sheet.flush()).resolves.toBe(true);
  expect(calls).toEqual([]);
});

it("says_a_canvas_is_gone_and_creates_nothing", async () => {
  const { fake, engine } = await setup();
  const sheet = createSheet(engine, "Gone.canvas");
  await sheet.load();
  expect(get(sheet.state).status).toBe("missing");
  expect(await fake.call("canvases", {})).toEqual(["Plan.canvas"]);
});

it("writes_a_removed_file_again_only_when_asked", async () => {
  const { engine, fake } = await setup();
  let removed = false;
  const created: string[] = [];
  const gone: Engine = {
    on: engine.on,
    async call(command, args) {
      if (removed && command === "create_canvas") {
        removed = false;
        created.push("Plan.canvas");
        return { path: "Plan.canvas", version: (await fake.call("read_canvas", { path: "Plan.canvas" })).version } as never;
      }
      if (removed && (command === "read_canvas" || command === "save_canvas")) return Promise.reject({ kind: "not_found" });
      return engine.call(command, args);
    },
  };
  const sheet = createSheet(gone, "Plan.canvas");
  await sheet.load();
  removed = true;
  sheet.change(board.parse(card(5))!);
  await wait(0);
  expect(get(sheet.state)).toMatchObject({ saving: "failed", conflict: false, error: { kind: "not_found" } });
  expect(created).toEqual([]);
  await sheet.keepMine();
  expect(created).toEqual(["Plan.canvas"]);
  expect(get(sheet.state)).toMatchObject({ saving: "saved" });
});

it("rereads_when_nothing_is_waiting", async () => {
  const { sheet, move, elsewhere, shown, disk } = await setup();
  await elsewhere(card(99));
  await sheet.reread();
  expect(shown()).toBe(99);
  sheet.undo();
  expect(shown()).toBe(99);

  await elsewhere(card(7));
  move(10, "text:a");
  await sheet.reread();
  expect(shown()).toBe(10);
  expect(await disk()).toBe(7);
});
