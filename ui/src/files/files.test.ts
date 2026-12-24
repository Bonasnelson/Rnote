import { describe, expect, it } from "vitest";
import type { Entry } from "../../../contract/types/Entry";
import { createFake } from "../engine/fake";
import { createLibrary, emptyPage, folderProblem, type Library } from "./library";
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

it("list_sorts_folders_first", () => {
  const entries = [note("b.md"), note("A.md"), folder("z"), note("z/2.md"), note("z/10.md"), folder("z/in"), note("z/in/x.md")];
  const names = (open: string[]) => rows(entries, new Set(open)).map((r) => `${r.depth}:${r.name}`);
  expect(names([])).toEqual(["0:z", "0:A", "0:b"]);
  expect(names(["z"])).toEqual(["0:z", "1:in", "1:2", "1:10", "0:A", "0:b"]);
});

it("list_hides_folders_without_notes", () => {
  const entries = [folder("code"), folder("code/src"), folder("work"), folder("work/2026"), note("work/2026/plan.md")];
  const all = rows(entries, new Set(["code", "work"]));
  expect(all.map((r) => `${r.depth}:${r.name} ${r.pos}/${r.size}`)).toEqual(["0:work 1/1", "1:2026 1/1"]);
  expect(rows([folder("code"), folder("code/src")], new Set())).toEqual([]);
});

it("large_list_renders_visible_rows_only", () => {
  const { start, end } = shown(10_000, 28 * 5000, 600);
  expect(start).toBeLessThanOrEqual(5000);
  expect(end - start).toBeLessThan(40);
  expect(shown(3, 0, 600)).toEqual({ start: 0, end: 3 });
  expect(shown(3, 9999, 600).start).toBeLessThanOrEqual(3);
});

it("arrows_move_and_fold", () => {
  const entries = [folder("z"), note("z/in"), note("b.md")];
  const shut = rows(entries, new Set());
  const open = rows(entries, new Set(["z"]));
  expect(step(shut, -1, "ArrowDown")).toEqual({ index: 0 });
  expect(step(shut, 1, "ArrowDown")).toEqual({ index: 1 });
  expect(step(shut, 0, "ArrowRight")).toEqual({ index: 0, toggle: true });
  expect(step(open, 0, "ArrowRight")).toEqual({ index: 1 });
  expect(step(open, 1, "ArrowLeft")).toEqual({ index: 0 });
  expect(step(open, 0, "ArrowLeft")).toEqual({ index: 0, toggle: true });
  expect(step(open, 2, "Enter")).toEqual({ index: 2, open: true });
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
    expect(now.entries).toEqual([note("new.md")]);
  });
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
