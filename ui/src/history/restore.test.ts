import { expect, it } from "vitest";
import { createFake } from "../engine/fake";
import { createSaver } from "../save/saver";
import { restore } from "./restore";

async function setup() {
  const fake = createFake({ "a.md": "on disk\n" });
  const saver = createSaver(fake, { changed: () => {} });
  saver.opened(await fake.call("read_note", { path: "a.md" }));
  const put: string[] = [];
  const run = () => restore(fake, saver, "a.md", "older\n", (text) => put.push(text));
  const newest = async () => {
    const [copy] = await fake.call("history", { path: "a.md" });
    return (await fake.call("read_history", { path: "a.md", id: copy!.id })).text;
  };
  return { fake, saver, put, run, newest };
}

it("saves and keeps the text being replaced, then puts the older one", async () => {
  const { fake, saver, put, run, newest } = await setup();
  saver.edited("a.md", "typed just now\n");
  expect(await run()).toBeUndefined();
  expect((await fake.call("read_note", { path: "a.md" })).text).toBe("typed just now\n");
  expect(await newest()).toBe("typed just now\n");
  expect(put).toEqual(["older\n"]);
  saver.close();
});

it("changes nothing when the current text cannot be kept", async () => {
  const { fake, saver, put, run } = await setup();
  fake.fail("keep_history", { kind: "disk_full" });
  expect(await run()).toMatch(/^Not restored\. /);
  expect(put).toEqual([]);
  saver.close();
});

it("changes nothing when the latest text cannot be saved first", async () => {
  const { fake, saver, put, run } = await setup();
  saver.edited("a.md", "typed just now\n");
  fake.fail("save_note", { kind: "disk_full" });
  expect(await run()).toBe("Not restored. Your latest text could not be saved first.");
  expect(put).toEqual([]);
  saver.close();
});

it("leaves a conflict to the usual question", async () => {
  const { fake, saver, put, run } = await setup();
  saver.edited("a.md", "typed just now\n");
  fake.write("a.md", "another program\n");
  expect(await run()).toBeUndefined();
  expect(saver.problem("a.md")?.kind).toBe("changed");
  expect(put).toEqual([]);
  saver.close();
});
