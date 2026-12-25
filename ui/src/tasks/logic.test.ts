import { describe, expect, it, vi } from "vitest";
import type { Task } from "../../../contract/types/Task";
import { createFake } from "../engine/fake";
import { createSaver } from "../save/saver";
import { boxTask, changeTask, groups } from "./logic";

const task = (text: string, more: Partial<Task> = {}): Task => ({
  path: "a.md", line: 1, raw: `- [ ] ${text}`, done: false, text,
  due: null, scheduled: null, done_on: null, priority: "normal", repeat: null, waiting: [], ...more,
});
const names = (list: Task[]) => list.map((one) => one.text);

describe("task lists", () => {
  const all = [
    task("no date"),
    task("urgent", { priority: "highest" }),
    task("late", { due: "2026-12-20" }),
    task("today", { due: "2026-12-24" }),
    task("today first", { due: "2026-12-24", priority: "high" }),
    task("next week", { due: "2026-12-30" }),
    task("old", { done: true, done_on: "2026-12-01" }),
    task("new", { done: true, done_on: "2026-12-23" }),
  ];

  it("puts each task in one list, the pressing ones first", () => {
    const found = groups(all, "2026-12-24");
    expect(names(found.inbox)).toEqual(["urgent", "no date"]);
    expect(names(found.today)).toEqual(["late", "today first", "today"]);
    expect(names(found.upcoming)).toEqual(["next week"]);
    expect(names(found.done)).toEqual(["new", "old"]);
  });
});

describe("changing a task", () => {
  const setup = () => {
    const engine = createFake({ "a.md": "- [ ] water the plants\n" });
    const saver = createSaver(engine, { changed: () => {} });
    return { engine, saver };
  };
  const at = { path: "a.md", line: 1, raw: "- [ ] water the plants" };

  it("changes the line and reads the note again", async () => {
    const { engine, saver } = setup();
    const reread = vi.fn(async () => {});
    expect(await changeTask(engine, saver, at, { kind: "done", done: true }, reread)).toBeNull();
    expect((await engine.call("read_note", { path: "a.md" })).text).toContain("- [x] water the plants");
    expect(reread).toHaveBeenCalledWith("a.md", expect.any(String));
  });

  it("says so when the line has changed meanwhile", async () => {
    const { engine, saver } = setup();
    const reread = vi.fn(async () => {});
    const found = await changeTask(engine, saver, { ...at, raw: "- [ ] other" }, { kind: "done", done: true }, reread);
    expect(found).toMatch(/changed meanwhile/);
    expect(reread).not.toHaveBeenCalled();
  });
});

describe("a tick box in the preview", () => {
  const two = [
    task("second", { line: 5, done: true }),
    task("first", { line: 2 }),
    task("elsewhere", { path: "b.md" }),
  ];

  it("is the task at the same place in the note", () => {
    expect(boxTask(two, "a.md", [false, true], 1)?.text).toBe("second");
    expect(boxTask(two, "a.md", [false, true], 0)?.text).toBe("first");
  });

  it("is no task when the boxes and the tasks of the note differ", () => {
    expect(boxTask(two, "a.md", [false], 0)).toBeNull();
    expect(boxTask(two, "a.md", [true, false], 0)).toBeNull();
  });
});
