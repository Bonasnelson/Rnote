import { get } from "svelte/store";
import { expect, it } from "vitest";
import type { Automation } from "../../../contract/types/Automation";
import { createFake } from "../engine/fake";
import { createRules, newRule } from "./store";

const types = [{ name: "chore", template: "", properties: [{ name: "status", kind: "status" as const, options: ["open", "done"] }] }];
const rule: Automation = { name: "close", note_type: "chore", trigger: { on: "created" }, set: [{ name: "status", value: "open" }] };

async function open() {
  const fake = createFake({});
  const list = await fake.call("note_types", {});
  await fake.call("save_note_types", { types, baseVersion: list.version });
  const store = createRules(fake);
  await store.load("one");
  return { fake, store };
}
const saved = async (fake: ReturnType<typeof createFake>) => (await fake.call("automations", {})).rules.map((one) => one.name);

it("writes the draft on save, and keeps it when refused", async () => {
  const { fake, store } = await open();
  store.edit((rules) => void rules.push(rule));
  expect(await saved(fake)).toEqual([]);
  await store.save();
  expect(await saved(fake)).toEqual(["close"]);
  expect(get(store.state).dirty).toBe(false);
  store.edit((rules) => void (rules[0].set = []));
  await store.save();
  expect(get(store.state).error).toContain("sets nothing");
  expect(get(store.state).rules[0].set).toEqual([]);
});

it("asks before writing over rules changed outside, and can keep either", async () => {
  const { fake, store } = await open();
  const theirs = await fake.call("save_automations", { rules: [{ ...rule, name: "theirs" }], baseVersion: "" });
  store.edit((rules) => void rules.push(rule));
  await store.save();
  expect(get(store.state).conflict).toBe(true);
  expect(await saved(fake)).toEqual(theirs.rules.map((one) => one.name));
  await store.keepMine();
  expect(await saved(fake)).toEqual(["close"]);
});

it("starts a rule that can be saved as it is", async () => {
  const { fake, store } = await open();
  store.edit((rules) => void rules.push(newRule(types, rules)!));
  store.edit((rules) => void rules.push(newRule(types, rules)!));
  await store.save();
  expect(await saved(fake)).toEqual(["rule", "rule 2"]);
  expect(newRule([], [])).toBeNull();
});
