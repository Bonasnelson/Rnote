import { describe, expect, it } from "vitest";
import type { EngineError } from "../../../contract/types/EngineError";
import type { Events } from "../../../contract/types/Events";
import type { Scenario } from "../../../contract/types/Scenario";
import type { Command } from "./engine";
import { createFake } from "./fake";

const scenarios = Object.values(
  import.meta.glob<Scenario>("../../../contract/scenarios/*.json", { eager: true, import: "default" }),
).filter((s) => s.phase === 1);

const eventNames: (keyof Events)[] = [
  "note_changed", "note_removed", "list_changed", "folder_unavailable", "index_progress", "rename_progress",
];

describe("scenarios_phase1", () => {
  it("finds the shared scenarios", () => expect(scenarios.length).toBeGreaterThanOrEqual(8));

  it.each(scenarios)("$name", async (scenario) => {
    const fake = createFake(scenario.folder.files as Record<string, string>);
    const seen: { name: string; payload: unknown }[] = [];
    for (const name of eventNames) fake.on(name, (payload) => seen.push({ name, payload }));
    const vars: Record<string, string> = { FOLDER: fake.folder };
    const fill = (value: object) =>
      JSON.parse(JSON.stringify(value), (_, v) =>
        typeof v === "string" && v.startsWith("$") ? vars[v.slice(1)] : v,
      );

    for (const step of scenario.steps) {
      if ("write" in step) fake.write(step.write.path, step.write.text);
      else if ("remove" in step) fake.remove(step.remove.path);
      else if ("event" in step) expect(seen).toContainEqual(expect.objectContaining({
        name: step.event.name,
        payload: expect.objectContaining(step.event.payload as object),
      }));
      else {
        const { request, ok, error, capture } = step.call;
        const answer = fake.call(request.command, fill(request.args));
        if (error !== undefined) await expect(answer).rejects.toMatchObject(error as object);
        else {
          const result = (await answer) as unknown as Record<string, string>;
          if (ok !== undefined) expect(result).toMatchObject(ok as object);
          for (const [name, field] of Object.entries(capture ?? {})) vars[name] = result[field as string]!;
        }
      }
    }
  });
});

describe("switches", () => {
  it("answers a command with the forced error until cleared, and changes nothing", async () => {
    const fake = createFake({ "a.md": "one\n" });
    const { version } = await fake.call("read_note", { path: "a.md" });
    const full: EngineError = { kind: "disk_full" };
    fake.fail("save_note", full);
    const save = () => fake.call("save_note", { path: "a.md", text: "two\n", baseVersion: version, edit: 1 });
    await expect(save()).rejects.toEqual(full);
    await expect(save()).rejects.toEqual(full);
    expect((await fake.call("read_note", { path: "a.md" })).text).toBe("one\n");
    fake.fail("save_note", null);
    await expect(save()).resolves.toHaveProperty("version");
  });

  it("forces an event to listeners until they stop listening", () => {
    const fake = createFake({});
    const got: string[] = [];
    const stop = fake.on("folder_unavailable", (p) => got.push(p.message));
    fake.emit("folder_unavailable", { message: "drive removed" });
    stop();
    fake.emit("folder_unavailable", { message: "again" });
    expect(got).toEqual(["drive removed"]);
  });

  it("opens a note read-only and refuses to save it", async () => {
    const fake = createFake({ "a.md": "one\n" });
    fake.readOnly("a.md", "encoding");
    const note = await fake.call("read_note", { path: "a.md" });
    expect(note.readOnly).toBe("encoding");
    const save = fake.call("save_note", { path: "a.md", text: "two\n", baseVersion: note.version, edit: 1 });
    await expect(save).rejects.toEqual({ kind: "read_only" });
  });

  it.each(["rename_note", "search"] as Command[])("says %s is not available yet", async (command) => {
    await expect(createFake({}).call(command, {} as never)).rejects.toEqual({ kind: "not_available_yet" });
  });
});

it("refuses names Windows or links cannot use", async () => {
  const fake = createFake({});
  const reason = async (path: string) =>
    fake.call("create_note", { path, text: null }).then(
      () => "accepted",
      (e: EngineError) => (e.kind === "invalid_name" ? e.reason.kind : e.kind),
    );
  expect(await reason("a#b.md")).toBe("character");
  expect(await reason("sub/lpt1.md")).toBe("reserved");
  expect(await reason("note .md")).toBe("trailing_dot_or_space");
  expect(await reason("sub /a.md")).toBe("trailing_dot_or_space");
  expect(await reason(".md")).toBe("empty");
  expect(await reason("x".repeat(260) + ".md")).toBe("too_long");
  expect(await reason("C:/x.md")).toBe("outside_folder");
  expect(await reason("Console.md")).toBe("accepted");
});
