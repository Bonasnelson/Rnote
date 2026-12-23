import { expect, it } from "vitest";
import { fakeShell, startFolder } from "./shell";

it("last_folder_reopens_if_it_is_there", async () => {
  const shell = fakeShell("C:\\Notes");
  expect(startFolder((await shell.load()).folders)).toBeNull();
  await shell.openFolder("C:\\Old");
  await shell.openFolder("C:\\Notes");
  expect(startFolder((await shell.load()).folders)).toBe("C:\\Notes");
  await shell.forgetFolder("C:\\Notes");
  expect(startFolder((await shell.load()).folders)).toBe("C:\\Old");
  expect(startFolder([{ path: "C:\\Gone", available: false }])).toBeNull();
});

it("open_tabs_are_kept_for_each_folder", async () => {
  const shell = fakeShell("C:\\Notes");
  await shell.openFolder("C:\\Notes");
  await shell.saveTabs("c:\\notes", [{ path: "a.md", cursor: 4 }], "a.md");
  await shell.openFolder("C:\\Other");
  await shell.openFolder("C:\\Notes");
  expect((await shell.load()).folders[0]).toMatchObject({ tabs: [{ path: "a.md", cursor: 4 }], active: "a.md" });
});
