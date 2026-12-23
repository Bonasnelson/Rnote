import { expect, it } from "vitest";
import { fakeShell } from "../start/shell";
import { applyTheme } from "./theme";

it("theme_follows_windows_unless_fixed", () => {
  const root = { dataset: {} as DOMStringMap };
  applyTheme("dark", root);
  expect(root.dataset.theme).toBe("dark");
  applyTheme("light", root);
  expect(root.dataset.theme).toBe("light");
  // With no attribute, the colour tokens follow Windows.
  applyTheme("windows", root);
  expect("theme" in root.dataset).toBe(false);
});

it("theme_and_zoom_are_remembered", async () => {
  const shell = fakeShell("C:\\Notes");
  expect(await shell.load()).toMatchObject({ theme: "windows", zoom: 1 });
  await shell.saveLook({ theme: "dark", zoom: 1.25 });
  expect(await shell.load()).toMatchObject({ theme: "dark", zoom: 1.25 });
});
