import { expect, it } from "vitest";
import { chord } from "./keys";

it("names_a_shortcut_and_leaves_altgr_alone", () => {
  const press = (key: string, mods: Partial<Record<"ctrlKey" | "shiftKey" | "altKey", boolean>>) =>
    chord({ key, ctrlKey: false, shiftKey: false, altKey: false, ...mods });
  expect(press("e", { ctrlKey: true, shiftKey: true })).toBe("Ctrl+Shift+E");
  expect(press(",", { ctrlKey: true })).toBe("Ctrl+,");
  expect(press("F6", { shiftKey: true })).toBe("Shift+F6");
  expect(press("n", { ctrlKey: true, altKey: true })).toBe("");
});
