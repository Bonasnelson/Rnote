import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { Engine } from "../engine/engine";
import { createFake } from "../engine/fake";
import { createSaver } from "./saver";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const wait = (ms: number) => vi.advanceTimersByTimeAsync(ms);

/** A saver on the fake engine with `a.md` open. Saves can be held back to act while one is under way. */
async function setup({ deaf = false } = {}) {
  const fake = createFake({ "a.md": "one\n", "b.md": "bee\n" });
  const sent: string[] = [];
  let gate: Promise<void> | undefined;
  let typing = false;
  const engine: Engine = {
    // Deaf: a save reaches the file before the news of the change does.
    on: deaf ? () => () => {} : fake.on,
    async call(command, args) {
      if (command === "save_note") {
        sent.push((args as { text: string }).text);
        await gate;
      }
      return fake.call(command, args);
    },
  };
  let writes = 0;
  const saver = createSaver(engine, { changed: () => {}, composing: () => typing, written: () => writes++ });
  const read = async (path: string) => (await fake.call("read_note", { path })).text;
  for (const path of ["a.md", "b.md"]) saver.opened(await fake.call("read_note", { path }));
  return {
    fake,
    saver,
    sent,
    read,
    writes: () => writes,
    kept: async () => (await fake.call("list_recovery", {})).map((copy) => copy.text),
    compose: (on: boolean) => (typing = on),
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

it("saves_after_idle_and_at_10s", async () => {
  const { saver, read, sent } = await setup();
  saver.edited("a.md", "two\n");
  await wait(999);
  expect(await read("a.md")).toBe("one\n");
  await wait(1);
  expect(await read("a.md")).toBe("two\n");
  expect(saver.state("a.md")).toBe("saved");

  // Typing that never pauses for a second is still written every 10 seconds.
  for (let i = 0; i < 40; i++) {
    saver.edited("a.md", `line ${i}\n`);
    await wait(500);
  }
  expect(sent).toEqual(["two\n", "line 19\n", "line 39\n"]);
});

it("says_when_it_has_written_a_file", async () => {
  const { fake, saver, writes } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  await wait(1000);
  expect(writes()).toBe(0);

  fake.fail("save_note", null);
  await saver.save("a.md");
  expect(writes()).toBe(1);

  fake.remove("a.md");
  await wait(0);
  await saver.saveAgain("a.md");
  expect(writes()).toBe(2);
});

it("recovery_text_follows_typing_and_goes_when_saved", async () => {
  const { saver, kept } = await setup();
  saver.edited("a.md", "t\n");
  await wait(299);
  expect(await kept()).toEqual([]);
  await wait(1);
  expect(await kept()).toEqual(["t\n"]);
  saver.edited("a.md", "ty\n");
  await wait(300);
  expect(await kept()).toEqual(["ty\n"]);
  await wait(700);
  expect(await kept()).toEqual([]);
});

it("one_save_in_flight", async () => {
  const { saver, sent, read, hold } = await setup();
  const release = hold();
  saver.edited("a.md", "two\n");
  await wait(1000);
  saver.edited("a.md", "three\n");
  await wait(20000);
  void saver.save("a.md");
  await wait(0);
  expect(sent).toEqual(["two\n"]);
  await release();
  expect(sent).toEqual(["two\n", "three\n"]);
  expect(await read("a.md")).toBe("three\n");
});

it("typing_during_save_stays_unsaved", async () => {
  const { saver, read, hold } = await setup();
  const release = hold();
  saver.edited("a.md", "two\n");
  await wait(1000);
  saver.edited("a.md", "three\n");
  await release();
  expect(saver.state("a.md")).toBe("saving");
  expect(await read("a.md")).toBe("two\n");
  // The next save builds on the version the first one wrote, so it is no conflict.
  await wait(1000);
  expect(await read("a.md")).toBe("three\n");
  expect(saver.state("a.md")).toBe("saved");
});

it("ime_composition_is_not_cut", async () => {
  const { saver, sent, compose } = await setup();
  compose(true);
  saver.edited("a.md", "に\n");
  await wait(15000);
  expect(sent).toEqual([]);
  saver.edited("a.md", "日本\n");
  compose(false);
  await wait(1000);
  expect(sent).toEqual(["日本\n"]);
});

it("composing_at_10s_does_not_stop_the_10s_save", async () => {
  const { saver, sent, compose } = await setup();
  // Typing that never pauses for a second, composing when the 10 s save falls due.
  for (let i = 0; i < 30; i++) {
    compose(i === 19);
    saver.edited("a.md", `line ${i}\n`);
    await wait(500);
  }
  expect(sent).toEqual(["line 20\n"]);
});

it("tab_switch_close_and_ctrl_s_save", async () => {
  const { saver, read } = await setup();
  // What a tab switch, a closing tab and Ctrl+S call: no waiting for the timer.
  saver.edited("a.md", "two\n");
  expect(await saver.save("a.md")).toBe(true);
  expect(await read("a.md")).toBe("two\n");
  // Before a folder switch, every note.
  saver.edited("a.md", "three\n");
  saver.edited("b.md", "buzz\n");
  expect(await saver.saveAll()).toBe(true);
  expect([await read("a.md"), await read("b.md")]).toEqual(["three\n", "buzz\n"]);
});

it("a_failed_save_says_so_keeps_the_text_and_tries_again", async () => {
  const { saver, fake, read, kept } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  expect(await saver.save("a.md")).toBe(false);
  expect(saver.state("a.md")).toBe("failed");
  expect([...saver.failed()]).toEqual(["a.md"]);
  expect(await kept()).toEqual(["two\n"]);
  fake.fail("save_note", null);
  expect(await saver.save("a.md")).toBe(true);
  expect(await read("a.md")).toBe("two\n");
  expect([...saver.failed()]).toEqual([]);
});

it("a_note_changed_or_removed_outside_is_not_written_again", async () => {
  const { saver, fake, sent, read, kept } = await setup({ deaf: true });
  fake.write("a.md", "theirs\n");
  fake.remove("b.md");
  saver.edited("a.md", "mine\n");
  saver.edited("b.md", "buzz\n");
  await wait(1000);
  saver.edited("a.md", "mine too\n");
  await wait(15000);
  expect(await saver.saveAll()).toBe(false);
  expect(sent).toEqual(["mine\n", "buzz\n"]);
  expect(await read("a.md")).toBe("theirs\n");
  expect([...saver.failed()].sort()).toEqual(["a.md", "b.md"]);
  expect((await kept()).sort()).toEqual(["buzz\n", "mine too\n"]);
});

it("a_conflict_that_kept_their_copy_counts_as_saved", async () => {
  const { saver, fake, sent } = await setup();
  fake.fail("save_note", { kind: "conflict", version: "after", theirCopy: "a (their copy).md" });
  saver.edited("a.md", "mine\n");
  expect(await saver.save("a.md")).toBe(true);
  expect(saver.state("a.md")).toBe("saved");
  expect(sent).toEqual(["mine\n"]);
});

it("a_closed_saver_writes_nothing_more", async () => {
  const { saver, sent, kept } = await setup();
  saver.edited("a.md", "two\n");
  saver.close();
  await wait(20000);
  expect(sent).toEqual([]);
  expect(await kept()).toEqual([]);
});
