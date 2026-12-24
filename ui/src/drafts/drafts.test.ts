import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createFake } from "../engine/fake";
import { fakeShell } from "../start/shell";
import { createDrafts, draftName, saveTarget, writeDraft } from "./drafts";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

async function start() {
  const shell = fakeShell("C:\\Notes");
  const drafts = createDrafts(shell);
  await drafts.load();
  return { shell, drafts };
}

it("edits_are_written_within_a_second", async () => {
  const { shell, drafts } = await start();
  const id = drafts.add();
  drafts.edit(id, "typed");
  drafts.place(id, 3);
  await vi.advanceTimersByTimeAsync(1000);
  expect(await shell.loadDrafts()).toEqual([{ id: 1, text: "typed", cursor: 3 }]);
});

it("flush_writes_at_once", async () => {
  const { shell, drafts } = await start();
  drafts.edit(drafts.add(), "last words");
  expect(await drafts.flush()).toBe(true);
  expect(await shell.loadDrafts()).toEqual([{ id: 1, text: "last words", cursor: 0 }]);
});

it("a_dropped_draft_is_gone", async () => {
  const { shell, drafts } = await start();
  const first = drafts.add();
  const second = drafts.add();
  drafts.drop(first);
  await drafts.flush();
  expect((await shell.loadDrafts()).map((draft) => draft.id)).toEqual([second]);
});

it("a_failed_write_keeps_the_text_and_retries", async () => {
  vi.spyOn(console, "warn").mockImplementation(() => {});
  const shell = fakeShell("C:\\Notes");
  let broken = true;
  const drafts = createDrafts({
    loadDrafts: shell.loadDrafts,
    saveDrafts: (next) => (broken ? Promise.reject(new Error("disk full")) : shell.saveDrafts(next)),
  });
  await drafts.load();
  drafts.edit(drafts.add(), "kept");
  expect(await drafts.flush()).toBe(false);
  broken = false;
  await vi.advanceTimersByTimeAsync(1000);
  expect((await shell.loadDrafts())[0]?.text).toBe("kept");
});

it("a_write_after_a_failed_read_keeps_the_old_drafts", async () => {
  const shell = fakeShell("C:\\Notes");
  await shell.saveDrafts([{ id: 1, text: "from before", cursor: 0 }]);
  let locked = true;
  const drafts = createDrafts({
    loadDrafts: () => (locked ? Promise.reject(new Error("locked")) : shell.loadDrafts()),
    saveDrafts: shell.saveDrafts,
  });
  await expect(drafts.load()).rejects.toThrow("locked");
  drafts.edit(drafts.add(), "new");
  locked = false;
  await drafts.flush();
  expect((await shell.loadDrafts()).map((draft) => draft.text).sort()).toEqual(["from before", "new"]);
});

it("save_target_stays_in_the_open_folder", () => {
  expect(saveTarget("C:\\Notes", "c:\\notes\\Work\\a.md")).toEqual({ folder: "C:\\Notes", path: "Work/a.md" });
  expect(saveTarget("C:\\", "C:\\a.md")).toEqual({ folder: "C:\\", path: "a.md" });
});

it("save_target_opens_another_folder", () => {
  expect(saveTarget("C:\\Notes", "C:\\Notes 2\\a.md")).toEqual({ folder: "C:\\Notes 2", path: "a.md" });
  expect(saveTarget(null, "D:\\a.md")).toEqual({ folder: "D:\\", path: "a.md" });
});

it("save_target_ends_in_md", () => {
  expect(saveTarget(null, "C:\\N\\todo").path).toBe("todo.md");
  expect(saveTarget(null, "C:\\N\\todo.txt").path).toBe("todo.txt.md");
  expect(saveTarget(null, "C:\\N\\todo.MD").path).toBe("todo.MD");
});

it("drafts_are_named_untitled", () => {
  expect([draftName(1), draftName(2)]).toEqual(["Untitled", "Untitled 2"]);
});

it("an_existing_name_keeps_the_draft", async () => {
  const fake = createFake({ "a.md": "old\n" });
  const { drafts } = await start();
  const id = drafts.add();
  drafts.edit(id, "new\n");
  expect(await writeDraft(fake, drafts, id, "a.md")).toEqual({ problem: "Not saved. “a” already exists." });
  expect(drafts.text(id)).toBe("new\n");
  expect((await fake.call("read_note", { path: "a.md" })).text).toBe("old\n");
  expect(await writeDraft(fake, drafts, id, "b.md")).toMatchObject({ written: "new\n", now: "new\n" });
  expect(drafts.text(id)).toBeUndefined();
  expect((await fake.call("read_note", { path: "b.md" })).text).toBe("new\n");
});
