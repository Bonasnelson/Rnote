import { describe, expect, it, vi } from "vitest";
import type { Entry } from "../../../contract/types/Entry";
import { createFake } from "../engine/fake";
import { createLibrary, emptyPage, folderProblem, type Library } from "./library";
import { CARD, cards, folderShown, grouped, HEADING, move, topOf, wanted, when } from "./cards";
import { nameProblem } from "./problems";
import { rows, shown, step } from "./tree";

const note = (path: string): Entry => ({ path, kind: "note" });
const folder = (path: string): Entry => ({ path, kind: "folder" });

it("bad_name_says_why", async () => {
  const fake = createFake({ "a.md": "" });
  const why = (path: string) => fake.call("create_note", { path, text: null }).then(() => "", (e) => nameProblem(e, path));
  expect(await why("what?.md")).toBe("A file name cannot contain “?”.");
  expect(await why("CON.md")).toBe("Windows keeps this name for itself.");
  expect(await why("end .md")).toBe("A file name cannot end with a dot or a space.");
  expect(await why(".md")).toBe("Type a name.");
  expect(await why(`${"x".repeat(300)}.md`)).toBe("This name is too long.");
  expect(await why("A.md")).toBe("“A” already exists.");
});

it("folder_rows_start_with_all_notes", () => {
  const entries = [note("b.md"), folder("z"), note("z/2.md"), folder("z/in"), note("z/in/x.md"), folder("a10"), note("a10/n.md"), folder("a2"), note("a2/n.md")];
  const names = (open: string[]) => rows(entries, new Set(open)).map((r) => `${r.depth}:${r.name} ${r.pos}/${r.size}`);
  expect(names([])).toEqual(["0:All notes 1/4", "0:a2 2/4", "0:a10 3/4", "0:z 4/4"]);
  expect(names(["z"])).toEqual(["0:All notes 1/4", "0:a2 2/4", "0:a10 3/4", "0:z 4/4", "1:in 1/1"]);
});

it("list_hides_folders_without_notes", () => {
  const entries = [folder("code"), folder("code/src"), folder("work"), folder("work/2026"), note("work/2026/plan.md")];
  expect(rows(entries, new Set(["work", "code"])).map((r) => r.path)).toEqual(["", "work", "work/2026"]);
  expect(rows([folder("code")], new Set()).map((r) => r.path)).toEqual([""]);
});

const dated = (path: string, modified: number): Entry => ({ path, kind: "note", modified });

it("cards_show_the_folder_and_below_newest_first", () => {
  const entries = [folder("w"), dated("w/old.md", 1), dated("w/in/new.md", 3), dated("b.md", 2), dated("a.md", 2), dated("wx.md", 9)];
  expect(cards(entries, "").map((c) => c.path)).toEqual(["wx.md", "w/in/new.md", "a.md", "b.md", "w/old.md"]);
  expect(cards(entries, "w").map((c) => c.name)).toEqual(["new", "old"]);
});

it("card_dates_are_short", () => {
  const now = new Date(2026, 11, 24, 15, 0);
  const at = (year: number, month: number, day: number) => when(new Date(year, month, day, 9, 5).getTime(), now);
  expect(at(2026, 11, 24)).toMatch(/9.05/);
  expect(at(2026, 10, 3)).toContain("3");
  expect(at(2026, 10, 3)).not.toMatch(/2026|9.05/);
  expect(at(2025, 11, 24)).toContain("2025");
});

describe("groups of cards", () => {
  /** The names and card counts of the groups, for notes written at these times. */
  const groups = (now: Date, ...times: Date[]) =>
    grouped(cards(times.map((at, i) => dated(`${i}.md`, at.getTime())), ""), now).map((group) => `${group.name} ${group.from}-${group.to}`);

  it("change_at_midnight", () => {
    const now = new Date(2026, 11, 24, 0, 1);
    expect(groups(now, new Date(2026, 11, 24, 0, 0), new Date(2026, 11, 23, 23, 59, 59), new Date(2026, 11, 23, 0, 0), new Date(2026, 11, 22, 23, 59))).toEqual([
      "Today 0-1",
      "Yesterday 1-3",
      "Previous 7 days 3-4",
    ]);
  });

  it("cross_a_month_and_a_year", () => {
    const now = new Date(2027, 0, 1, 9, 0);
    expect(groups(now, new Date(2026, 11, 31, 8, 0), new Date(2026, 11, 25, 0, 0), new Date(2026, 11, 24, 23, 59), new Date(2026, 0, 1, 9, 0))).toEqual([
      "Yesterday 0-1",
      "Previous 7 days 1-2",
      "Older 2-4",
    ]);
    expect(groups(new Date(2026, 2, 1, 9, 0), new Date(2026, 1, 28, 9, 0), new Date(2026, 1, 22, 0, 0), new Date(2026, 1, 21, 9, 0))).toEqual(["Yesterday 0-1", "Previous 7 days 1-2", "Older 2-3"]);
  });

  it("have_none_for_an_empty_list", () => {
    expect(groups(new Date(2026, 11, 24))).toEqual([]);
  });

  it("keep_a_note_from_a_fast_clock_under_today_and_one_with_no_date_under_older", () => {
    expect(groups(new Date(2026, 11, 24, 9, 0), new Date(2026, 11, 25, 9, 0), new Date(0))).toEqual(["Today 0-1", "Older 1-2"]);
  });

  it("push_the_cards_down_by_a_heading_each", () => {
    const days = [new Date(2026, 11, 24, 8, 0), new Date(2026, 11, 24, 7, 0), new Date(2026, 11, 23, 8, 0), new Date(2025, 0, 1)];
    const found = grouped(cards(days.map((at, i) => dated(`${i}.md`, at.getTime())), ""), new Date(2026, 11, 24, 9, 0));
    expect([0, 1, 2, 3].map((index) => topOf(found, index))).toEqual([HEADING, HEADING + CARD, 2 * HEADING + 2 * CARD, 3 * HEADING + 3 * CARD]);
  });

  it("never_hide_a_card_that_is_in_view", () => {
    const now = new Date(2026, 11, 24, 9, 0);
    const times = Array.from({ length: 400 }, (_, i) => new Date(2026, 11, 24 - Math.min(i, 20), 8, 0));
    const all = cards(times.map((at, i) => dated(`${i}.md`, at.getTime())), "");
    const found = grouped(all, now);
    for (let top = 0; top < 400 * CARD; top += 37) {
      const { start, end } = shown(all.length, top, 600, CARD);
      const inView = all.flatMap((_, i) => (topOf(found, i) + CARD > top && topOf(found, i) < top + 600 ? [i] : []));
      expect(inView.every((i) => i >= start && i < end)).toBe(true);
    }
  });
});

it("card_text_is_asked_for_new_and_changed_cards_only", () => {
  const shownCards = cards([dated("a.md", 1), dated("b.md", 2), dated("c.md", 3)], "");
  const have = new Map([["a.md", { modified: 1, text: "" }], ["b.md", { modified: 1, text: "old" }]]);
  expect(wanted(shownCards, have)).toEqual(["c.md", "b.md"]);
});

it("arrows_move_between_cards", () => {
  expect(["ArrowDown", "ArrowUp", "Home", "End", "Enter", "x"].map((key) => move(5, 2, key))).toEqual([3, 1, 0, 4, 2, null]);
  expect([move(5, 4, "ArrowDown"), move(5, -1, "ArrowDown"), move(0, -1, "End")]).toEqual([4, 0, null]);
  expect(shown(10_000, 96 * 5000, 600, 96)).toEqual({ start: 4995, end: 5012 });
});

it("large_list_renders_visible_rows_only", () => {
  const { start, end } = shown(10_000, 28 * 5000, 600);
  expect(start).toBeLessThanOrEqual(5000);
  expect(end - start).toBeLessThan(40);
  expect(shown(3, 0, 600)).toEqual({ start: 0, end: 3 });
  expect(shown(3, 9999, 600).start).toBeLessThanOrEqual(3);
});

it("arrows_move_and_fold", () => {
  const entries = [folder("z"), folder("z/in"), note("z/in/a.md")];
  const shut = rows(entries, new Set());
  const open = rows(entries, new Set(["z"]));
  expect(step(shut, -1, "ArrowDown")).toEqual({ index: 0 });
  expect(step(shut, 0, "ArrowDown")).toEqual({ index: 1 });
  expect(step(shut, 1, "ArrowRight")).toEqual({ index: 1, toggle: true });
  expect(step(open, 1, "ArrowRight")).toEqual({ index: 2 });
  expect(step(open, 2, "ArrowLeft")).toEqual({ index: 1 });
  expect(step(open, 1, "ArrowLeft")).toEqual({ index: 1, toggle: true });
  expect(step(open, 1, "Enter")).toEqual({ index: 1, toggle: true });
  expect(step(open, 0, "Enter")).toEqual({ index: 0 });
  expect(step(open, 0, "x")).toBeNull();
});

it("no_folder_is_not_an_error", async () => {
  const fake = createFake({ "a.md": "" });
  let now!: Library;
  const library = createLibrary(fake, (state) => (now = state));
  await library.open(null);
  expect([now.status, now.path, now.reason]).toEqual(["none", "", ""]);
  expect(folderProblem(now)).toBeUndefined();
  expect(emptyPage(now)).toEqual({ text: "No note open. Ctrl+N writes a new one.", fix: "new" });
});

describe("library", () => {
  it("a_note_the_engine_is_asked_to_make_joins_the_list", async () => {
    const fake = createFake({ "a.md": "" });
    let now!: Library;
    const library = createLibrary(fake, (state) => (now = state));
    await library.open(fake.folder);
    await library.engine.call("create_note", { path: "Daily/2026-12-24.md", text: "" });
    await library.engine.call("create_record", { noteType: "book", path: "Emma.md", values: [], today: "2026-12-24" });
    await library.engine.call("log", { date: "2026-12-23", change: { kind: "habit", name: "Walk", done: true } });
    const listed = now.entries.filter((e) => e.kind === "note").map((e) => e.path);
    expect(listed.sort()).toEqual(["Daily/2026-12-23.md", "Daily/2026-12-24.md", "Emma.md", "a.md"]);
  });

  it("unreachable_folder_keeps_the_list", async () => {
    const fake = createFake({ "a.md": "" });
    let now!: Library;
    const library = createLibrary(fake, (state) => (now = state));
    await library.open(fake.folder);
    expect([now.status, now.entries.length]).toEqual(["ready", 1]);
    fake.emit("folder_unavailable", { message: "The drive was removed." });
    expect([now.status, now.reason, now.entries.length]).toEqual(["lost", "The drive was removed.", 1]);
    fake.fail("list_entries", { kind: "folder_unavailable", message: "Still gone." });
    await library.open(fake.folder);
    expect([now.status, now.reason, now.entries.length]).toEqual(["lost", "Still gone.", 1]);
  });

  it("says a folder it never read is unreadable, and follows later changes", async () => {
    const fake = createFake({});
    let now!: Library;
    const library = createLibrary(fake, (state) => (now = state));
    await library.open("C:\\Gone");
    expect([now.status, now.reason]).toEqual(["unreadable", "C:\\Gone is not there"]);
    await library.open(fake.folder);
    fake.write("new.md", "");
    await Promise.resolve();
    expect(now.entries).toEqual([{ ...note("new.md"), modified: expect.any(Number) }]);
  });
});

it("a_changed_note_refreshes_the_list_at_most_every_2s", async () => {
  vi.useFakeTimers({ now: 0 });
  const fake = createFake({ "a.md": "" });
  let now!: Library;
  const library = createLibrary(fake, (state) => (now = state));
  await library.open(fake.folder);
  const at = async (ms: number) => {
    await vi.advanceTimersByTimeAsync(ms - Date.now());
    return now.entries[0]!.modified;
  };

  await at(1000);
  fake.write("a.md", "one");
  expect(await at(1000)).toBe(1000);
  await at(1500);
  fake.write("a.md", "two");
  expect(await at(2999)).toBe(1000);
  expect(await at(3000)).toBe(1500);
  // A quiet stretch, and the next change shows at once again.
  await at(9000);
  fake.write("a.md", "three");
  expect(await at(9000)).toBe(9000);
  // Once closed, a change still waiting is not read.
  await at(9500);
  fake.write("a.md", "four");
  library.close();
  expect(await at(20000)).toBe(9000);
  vi.useRealTimers();
});

it("a_folder_without_notes_is_no_longer_shown", () => {
  const entries = [folder("x"), folder("xy"), note("xy/a.md"), folder("p"), folder("p/q"), note("p/q/b.md")];
  expect(folderShown(entries, "xy")).toBe("xy");
  expect(folderShown(entries, "p")).toBe("p");
  expect(folderShown(entries, "x")).toBe("");
  expect(folderShown(entries, "gone")).toBe("");
  expect(folderShown(entries, "")).toBe("");
});

it("the_empty_page_says_what_is_wrong", () => {
  const at = (status: Library["status"], entries: Entry[] = [], reason = "") =>
    emptyPage({ path: "C:\\Notes", status, reason, entries });
  expect(at("reading")).toBeUndefined();
  expect(at("ready", [note("a.md")])).toEqual({
    text: "No note open. Choose one in Notes, or Ctrl+N writes a new one.",
    fix: "new",
  });
  expect(at("ready")).toEqual({ text: "This folder has no notes. Ctrl+N writes the first one.", fix: "new" });
  // The file list says what is wrong with the folder; a new note can still be written.
  expect(at("unreadable", [], "Access is denied.")).toEqual({ text: "No note open. Ctrl+N writes a new one.", fix: "new" });
  const problem = { path: "C:\\Notes", status: "unreadable", reason: "Access is denied.", entries: [] } as const;
  expect(folderProblem({ ...problem, entries: [] })).toBe("Can't read C:\\Notes. Access is denied.");
  expect(at("lost", [note("a.md")], "Access is denied.")).toEqual({
    // Says first that nothing is gone; the engine's reason has no full stop of its own.
    text: "Can't reach C:\\Notes. RNotes has deleted no note, and keeps what you type. Access is denied.",
    fix: "retry",
  });
});
