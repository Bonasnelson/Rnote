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

it("a_tag_colour_is_kept_by_name_in_any_case", async () => {
  const shell = fakeShell("C:\\Notes");
  expect((await shell.load()).tagColors).toEqual({});
  await shell.setTagColor("Work", "green");
  await shell.setTagColor("WORK", "red");
  expect((await shell.load()).tagColors).toEqual({ work: "red" });
});

it("the_title_bar_buttons_act_on_the_window", async () => {
  const shell = fakeShell("C:\\Notes");
  const seen: boolean[] = [];
  const stop = shell.frame.onMaximized((maximized) => seen.push(maximized));
  await shell.frame.toggleMaximize();
  await shell.frame.toggleMaximize();
  stop();
  await shell.frame.toggleMaximize();
  expect(seen).toEqual([false, true, false]);
  // Closing asks first, as when Windows closes it.
  let asked = 0;
  shell.onClose(async () => ++asked > 1);
  await shell.frame.close();
  expect(asked).toBe(1);
});

it("drafts_are_kept", async () => {
  const shell = fakeShell("C:\\Notes");
  expect(await shell.loadDrafts()).toEqual([]);
  const draft = { id: 1, text: "first", cursor: 5 };
  await shell.saveDrafts([draft]);
  draft.text = "typed after the write";
  expect(await shell.loadDrafts()).toEqual([{ id: 1, text: "first", cursor: 5 }]);
  await shell.saveDrafts([]);
  expect(await shell.loadDrafts()).toEqual([]);
});

it("save_as_gives_what_the_person_picked", async () => {
  const shell = fakeShell("C:\\Notes");
  expect(await shell.pickSave(null)).toBeNull();
  shell.savesAs("C:\\Notes\\a.md");
  expect(await shell.pickSave("C:\\Notes")).toBe("C:\\Notes\\a.md");
});
