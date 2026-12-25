import { describe, expect, it } from "vitest";
import type { DayLog } from "../../../contract/types/DayLog";
import { createFake } from "../engine/fake";
import { changeLog, clockNow, habitList, running, spent, startSteps } from "./habits";

const day = (date: string, habits: string[], times: DayLog["times"] = []): DayLog => ({ date, habits, times });
const time = (start: string, end: string | null, label: string) => ({ start, end, label, minutes: end === null ? null : 1 });

describe("habits and time", () => {
  it("lists every habit once, ticked when today has it, whatever its case", () => {
    const days = [day("2026-12-20", ["Walk", "read"]), day("2026-12-24", ["walk"])];
    expect(habitList(days, "2026-12-24")).toEqual([
      { name: "read", done: false },
      { name: "walk", done: true },
    ]);
  });

  it("finds a time still running today or since yesterday, not an older one", () => {
    const open = [time("23:00", null, "Night")];
    expect(running([day("2026-12-23", [], open)], "2026-12-24")).toEqual({ date: "2026-12-23", start: "23:00", label: "Night" });
    expect(running([day("2026-12-22", [], open)], "2026-12-24")).toBeNull();
    expect(running([day("2026-12-24", [], [time("09:00", "10:00", "Done")])], "2026-12-24")).toBeNull();
  });

  it("stops yesterday's running time in yesterday's note before starting one today", () => {
    const night = { date: "2026-12-23", start: "23:00", label: "Night" };
    expect(startSteps(night, "2026-12-24", "Work", "08:00")).toEqual([
      ["2026-12-23", { kind: "stop", at: "08:00" }],
      ["2026-12-24", { kind: "start", label: "Work", at: "08:00" }],
    ]);
    expect(startSteps({ ...night, date: "2026-12-24" }, "2026-12-24", "Work", "08:00")).toEqual([
      ["2026-12-24", { kind: "start", label: "Work", at: "08:00" }],
    ]);
  });

  it("writes times in words and the clock with two digits", () => {
    expect([spent(0), spent(5), spent(60), spent(125)]).toEqual(["0 min", "5 min", "1 h", "2 h 05 min"]);
    expect(clockNow(new Date(2026, 11, 24, 7, 4))).toBe("07:04");
  });

  it("saves the open daily note before writing in it and reads it again after", async () => {
    const fake = createFake({ "Daily/2026-12-24.md": "# 2026-12-24\n\n" });
    const seen: string[] = [];
    const saver = { save: async () => (seen.push("saved"), true), text: () => "shown" };
    const reread = async (path: string, shown: string) => void seen.push(`reread ${path} ${shown}`);
    expect(await changeLog(fake, saver, "2026-12-24", { kind: "habit", name: "Walk", done: true }, reread)).toBeNull();
    expect((await fake.call("read_note", { path: "Daily/2026-12-24.md" })).text).toContain("- habit: Walk");
    expect(seen).toEqual(["saved", "reread Daily/2026-12-24.md shown"]);
  });

  it("writes nothing when the open note cannot be saved, and says why an edit was refused", async () => {
    const fake = createFake({ "Daily/2026-12-24.md": "# 2026-12-24\n\n" });
    const stuck = { save: async () => false, text: () => "" };
    const fine = { save: async () => true, text: () => "" };
    const none = async () => {};
    expect(await changeLog(fake, stuck, "2026-12-24", { kind: "habit", name: "Walk", done: true }, none)).toBe(
      "Not changed. The open note could not be saved first.",
    );
    expect((await fake.call("read_note", { path: "Daily/2026-12-24.md" })).text).toBe("# 2026-12-24\n\n");
    expect(await changeLog(fake, fine, "2026-12-24", { kind: "stop", at: "09:00" }, none)).toBe("No time is running.");
  });
});
