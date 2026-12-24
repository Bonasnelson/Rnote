import { expect, it } from "vitest";
import { createFake } from "../engine/fake";
import { title } from "../files/tree";
import { labels } from "../tabs/tabs";
import { isFile, withFiles } from "./outside";

const path = "C:\\Elsewhere\\todo.txt";

it("tells a chosen file's full path from a note's path in the folder", () => {
  expect([path, "\\\\server\\share\\a.md", "a.md", "work/Plan.md", "|1"].map(isFile)).toEqual([true, true, false, false, false]);
});

it("names a chosen file by its last part, and by its folder beside one of the same name", () => {
  expect(title("C:\\Elsewhere\\Plan.md")).toBe("Plan");
  expect(labels([path, "D:\\Other\\todo.txt"]).map(({ name, folder }) => [name, folder])).toEqual([
    ["todo.txt", "C:\\Elsewhere"],
    ["todo.txt", "D:\\Other"],
  ]);
});

it("reads, saves and writes back a chosen file through the file calls, never as a note", async () => {
  const fake = createFake({ "a.md": "note" });
  fake.chooseFile(path, "one");
  const engine = withFiles(fake);
  const disk = await engine.call("read_note", { path });
  await engine.call("save_note", { path, text: "two", baseVersion: disk.version, edit: 1 });
  expect((await fake.call("read_file", { path })).note!.text).toBe("two");
  fake.chooseFile(path, null);
  await expect(engine.call("read_note", { path })).rejects.toMatchObject({ kind: "not_found" });
  await engine.call("create_note", { path, text: "back" });
  expect((await engine.call("read_note", { path })).text).toBe("back");
  expect(await fake.call("note_names", {})).toHaveLength(1);
});

it("keeps unsaved text with the chosen file, offers no copy of it, and leaves notes alone", async () => {
  const fake = createFake({ "a.md": "note" });
  fake.chooseFile(path, "one");
  const engine = withFiles(fake);
  const { version } = await engine.call("read_note", { path });
  await engine.call("keep_unsaved", { path, text: "half", baseVersion: version, edit: 2 });
  expect((await fake.call("read_file", { path })).unsaved!.text).toBe("half");
  await expect(engine.call("save_copy", { path, text: "half" })).rejects.toMatchObject({ kind: "other" });
  const note = await engine.call("read_note", { path: "a.md" });
  await engine.call("save_note", { path: "a.md", text: "new", baseVersion: note.version, edit: 3 });
  expect((await fake.call("read_note", { path: "a.md" })).text).toBe("new");
});
