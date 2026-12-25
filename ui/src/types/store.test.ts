import { get } from "svelte/store";
import { expect, it } from "vitest";
import type { NoteType } from "../../../contract/types/NoteType";
import { createFake } from "../engine/fake";
import { createTypes } from "./store";

const add = (name: string) => (types: NoteType[]) => void types.push({ name, template: "", properties: [] });
const names = (store: ReturnType<typeof createTypes>) => get(store.state).types.map((type) => type.name);

async function open(fake = createFake({})) {
  const store = createTypes(fake);
  await store.load("one");
  return { fake, store };
}

it("keeps an unsaved draft when loaded again, and drops it for another folder", async () => {
  const { store } = await open();
  store.edit(add("recipe"));
  await store.load("one");
  expect(names(store)).toContain("recipe");
  expect(get(store.state).dirty).toBe(true);
  await store.load("two");
  expect(names(store)).not.toContain("recipe");
  expect(get(store.state).dirty).toBe(false);
});

it("writes the draft on save and keeps it when refused", async () => {
  const { fake, store } = await open();
  store.edit(add("type!"));
  await store.save();
  expect(get(store.state)).toMatchObject({ dirty: true, error: expect.stringContaining("type!") });
  store.edit((types) => (types.at(-1)!.name = " recipe "));
  await store.save();
  expect(get(store.state)).toMatchObject({ dirty: false, error: null });
  expect((await fake.call("note_types", {})).types.at(-1)!.name).toBe("recipe");
});

it("asks before saving over a change made elsewhere, and can keep either", async () => {
  const { fake, store } = await open();
  const other = (await open(fake)).store;
  store.edit(add("mine"));
  other.edit(add("theirs"));
  await other.save();
  await store.save();
  expect(get(store.state).conflict).toBe(true);
  expect(names(store)).toContain("mine");
  await store.keepMine();
  expect((await fake.call("note_types", {})).types.map((t) => t.name)).toContain("mine");
  other.edit(add("late"));
  await other.save();
  await other.discard();
  expect(names(other)).not.toContain("late");
});

it("does not lose what is typed while a save is on its way", async () => {
  const fake = createFake({});
  let during = () => {};
  const call = fake.call.bind(fake);
  fake.call = ((name, args) => (name === "save_note_types" && during(), call(name, args))) as typeof fake.call;
  const { store } = await open(fake);
  store.edit(add("first"));
  during = () => store.edit(add("second"));
  await store.save();
  expect(names(store)).toContain("second");
  expect(get(store.state).dirty).toBe(true);
  during = () => {};
  await store.save();
  expect(get(store.state).dirty).toBe(false);
});
