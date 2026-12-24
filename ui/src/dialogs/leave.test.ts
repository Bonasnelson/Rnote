import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createFake } from "../engine/fake";
import { createSaver } from "../save/saver";
import { letGo, type Choice, type Question } from "./leave";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

async function setup() {
  const fake = createFake({ "a.md": "one\n" });
  const listed: string[][] = [];
  // The engine reports no list change for the app's own writes, so the saver has to.
  const created = async () => void listed.push((await fake.call("list_entries", {})).map((entry) => entry.path));
  const saver = createSaver(fake, { changed: () => {}, created: () => void created() });
  saver.opened(await fake.call("read_note", { path: "a.md" }));
  const asked: Question[] = [];
  const copied: string[] = [];
  const moved: string[] = [];
  const answers: Choice[] = [];
  const leave = (...given: Choice[]) => {
    answers.push(...given);
    return letGo(saver, "a.md", {
      ask: async (question) => (asked.push(question), answers.shift() ?? "cancel"),
      moved: (_, to) => moved.push(to),
      copy: async (text) => void copied.push(text),
    });
  };
  const kept = async () => (await fake.call("list_recovery", {})).map((copy) => copy.text);
  return { fake, saver, asked, copied, moved, listed, leave, kept };
}

it("close_never_drops_unsaved_text", async () => {
  const { fake, saver, asked, copied, leave, kept } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  expect(await leave("cancel")).toBeNull();
  expect(asked[0]).toMatchObject({ heading: "“a” is not saved", focus: "save_copy" });
  expect(asked[0]!.body).toBe(
    "The disk is full. Keep for later stores your text in RNotes and brings it back when this folder next opens.",
  );
  expect(asked[0]!.choices.map((c) => c.id)).toEqual(["save_copy", "keep", "cancel"]);
  expect(saver.text("a.md")).toBe("two\n");

  // A recovery copy that cannot be written either keeps the app open.
  fake.fail("keep_unsaved", { kind: "disk_full" });
  expect(await leave("keep", "copy_all")).toBeNull();
  expect(copied).toEqual(["two\n"]);
  expect(saver.text("a.md")).toBe("two\n");

  fake.fail("keep_unsaved", null);
  expect(await leave("keep")).toBe("a.md");
  expect(await kept()).toEqual(["two\n"]);
});

it("save_a_copy_lets_the_tab_go", async () => {
  const { fake, saver, moved, leave } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  expect(await leave("save_copy")).toBe("a (my copy).md");
  expect(moved).toEqual(["a (my copy).md"]);
});

it("closing_a_removed_note_asks_first", async () => {
  const { fake, saver, asked, leave, kept } = await setup();
  saver.edited("a.md", "two\n");
  fake.remove("a.md");
  await vi.advanceTimersByTimeAsync(1000);
  expect(await leave("cancel")).toBeNull();
  expect(asked[0]).toMatchObject({ heading: "Close “a”?", focus: "cancel" });
  expect(asked[0]!.choices.map((c) => c.id)).toEqual(["save_again", "discard", "cancel"]);
  expect(await leave("discard")).toBe("a.md");
  expect(await kept()).toEqual([]);
});

it("save_again_from_the_close_dialog_brings_the_note_back_to_the_list", async () => {
  const { fake, saver, listed, leave } = await setup();
  saver.edited("a.md", "two\n");
  fake.remove("a.md");
  await vi.advanceTimersByTimeAsync(1000);
  expect(await leave("save_again")).toBe("a.md");
  expect(listed).toEqual([["a.md"]]);
});

it("a_note_that_saves_is_let_go_without_a_question", async () => {
  const { saver, asked, leave } = await setup();
  saver.edited("a.md", "two\n");
  expect(await leave()).toBe("a.md");
  expect(asked).toEqual([]);
});
