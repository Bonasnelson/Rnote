import { get } from "svelte/store";
import { expect, it } from "vitest";
import { createFake } from "../engine/fake";
import { createAi } from "./store";

it("sends a key only when one was typed or is to be removed", async () => {
  const sent: unknown[] = [];
  const fake = createFake({});
  const store = createAi({ ...fake, call: (name, args) => (name === "ai_configure" && sent.push((args as { key: unknown }).key), fake.call(name, args)) });
  await store.load();
  const draft = { provider: "cloud" as const, localModel: "", cloudModel: "" };
  await store.configure(draft, " abc ", false);
  await store.configure(draft, "  ", false);
  await store.configure(draft, "", true);
  expect(sent).toEqual(["abc", null, ""]);
  expect(get(store.state).settings).toMatchObject({ provider: "cloud", hasKey: false });
});
