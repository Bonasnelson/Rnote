import { describe, expect, it } from "vitest";
import type { Task } from "../../../contract/types/Task";
import { createFake } from "../engine/fake";
import { addDays, dailyPath, makeNote, review, reviewText } from "./logic";

const task = (text: string, more: Partial<Task> = {}): Task => ({
  path: "Work/a.md", line: 1, raw: `- [ ] ${text}`, done: false, text,
  due: null, scheduled: null, done_on: null, priority: "normal", repeat: null, waiting: [], ...more,
});
/** Local noon, so the day is the same in every time zone. */
const at = (day: string) => new Date(`${day}T12:00:00`).getTime();

describe("days", () => {
  it("steps over months and years", () => {
    expect(addDays("2026-12-28", 7)).toBe("2027-01-04");
    expect(addDays("2027-03-01", -1)).toBe("2027-02-28");
  });

  it("names the daily note", () => expect(dailyPath("2026-12-24")).toBe("Daily/2026-12-24.md"));
});

describe("the weekly review", () => {
  const found = review(
    [
      task("someday"),
      task("far", { due: "2027-02-01" }),
      task("soon", { due: "2026-12-30" }),
      task("late", { due: "2026-12-01" }),
      task("done in range", { done: true, done_on: "2026-12-18" }),
      task("done before", { done: true, done_on: "2026-12-17" }),
    ],
    [
      { path: "old.md", kind: "note", modified: at("2026-12-17") },
      { path: "a.md", kind: "note", modified: at("2026-12-18") },
      { path: "b.md", kind: "note", modified: at("2026-12-24") },
      { path: "Work", kind: "folder" },
    ],
    [
      { path: "key.md", tags: ["Important"] },
      { path: "other.md", tags: ["work"] },
    ],
    "2026-12-24",
  );

  it("takes the last 7 days including today", () => {
    expect(found.done.map((one) => one.text)).toEqual(["done in range"]);
    expect(found.changed).toEqual(["b.md", "a.md"]);
  });

  it("puts overdue tasks first, then the next 7 days, then the rest", () =>
    expect(found.open.map((one) => one.text)).toEqual(["late", "soon", "far", "someday"]));

  it("finds the important notes", () => expect(found.important).toEqual(["key.md"]));

  it("is written as a note with links", () => {
    const text = reviewText("2026-12-24", found);
    expect(text).toContain("# Review 2026-12-24\n");
    expect(text).toContain("- done in range ([[Work/a]])");
    expect(text).toContain("- late, due 2026-12-01 ([[Work/a]])");
    expect(text).toContain("## Important\n\n- [[key]]");
    expect(text).not.toContain("- [ ]");
  });

  it("lists the week's events only when there are some", () => {
    expect(reviewText("2026-12-24", found)).not.toContain("## Events");
    expect(reviewText("2026-12-24", found, ["- 2026-12-22 Stand-up"])).toContain("## Events\n\n- 2026-12-22 Stand-up\n");
  });
});

describe("a note made only once", () => {
  it("never writes over an existing one", async () => {
    const engine = createFake({ "Daily/2026-12-24.md": "mine\n" });
    expect(await makeNote(engine, "Daily/2026-12-24.md", "# new\n")).toBe(false);
    expect((await engine.call("read_note", { path: "Daily/2026-12-24.md" })).text).toBe("mine\n");
    expect(await makeNote(engine, "Daily/2026-12-25.md", "# new\n")).toBe(true);
    expect((await engine.call("read_note", { path: "Daily/2026-12-25.md" })).text).toBe("# new\n");
  });
});
