import { expect, it } from "vitest";
import { chord, nextZone } from "./keys";

it("names_a_shortcut_and_leaves_altgr_alone", () => {
  const press = (key: string, mods: Partial<Record<"ctrlKey" | "shiftKey" | "altKey", boolean>>) =>
    chord({ key, ctrlKey: false, shiftKey: false, altKey: false, ...mods });
  expect(press("e", { ctrlKey: true, shiftKey: true })).toBe("Ctrl+Shift+E");
  expect(press(",", { ctrlKey: true })).toBe("Ctrl+,");
  expect(press("F6", { shiftKey: true })).toBe("Shift+F6");
  expect(press("n", { ctrlKey: true, altKey: true })).toBe("");
});

it("f6_order_includes_bar", () => {
  const all = ["note", "margin", "tabs", "problem", "list"] as const;
  expect(nextZone(all, "tabs", 1)).toBe("list");
  expect(nextZone(all, "list", 1)).toBe("problem");
  expect(nextZone(all, "problem", 1)).toBe("note");
  expect(nextZone(all, "margin", 1)).toBe("tabs");
  expect(nextZone(all, "note", -1)).toBe("problem");
  expect(nextZone(["note", "tabs"], "note", 1)).toBe("tabs");
  expect(nextZone(all, undefined, 1)).toBe("tabs");
  expect(nextZone(all, undefined, -1)).toBe("margin");
});

it("f6_reaches_the_toolbar", () => {
  const all = ["note", "toolbar", "tabs", "problem", "list"] as const;
  expect(nextZone(all, "list", 1)).toBe("toolbar");
  expect(nextZone(all, "toolbar", 1)).toBe("problem");
  expect(nextZone(all, "problem", -1)).toBe("toolbar");
  expect(nextZone(["tabs", "toolbar", "note"], "note", -1)).toBe("toolbar");
});

it("f6_reaches_the_cards_after_the_folders", () => {
  const all = ["toolbar", "cards", "list", "note"] as const;
  expect(nextZone(all, "list", 1)).toBe("cards");
  expect(nextZone(all, "cards", 1)).toBe("toolbar");
});
