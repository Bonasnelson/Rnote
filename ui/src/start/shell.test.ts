import { expect, it } from "vitest";
import { fakeShell, startFolder } from "./shell";

it("last_folder_reopens_if_it_is_there", async () => {
  const shell = fakeShell("C:\\Notes");
  expect(startFolder(await shell.load())).toBeNull();
  await shell.openFolder("C:\\Old");
  await shell.openFolder("C:\\Notes");
  expect(startFolder(await shell.load())).toBe("C:\\Notes");
  await shell.forgetFolder("C:\\Notes");
  expect(startFolder(await shell.load())).toBe("C:\\Old");
  expect(startFolder([{ path: "C:\\Gone", available: false }])).toBeNull();
});
