import { expect, it } from "vitest";
import { docked, initial, resize, toggle } from "./panels";

const shown = (width: number, s = initial) => [docked(s, "list", width), docked(s, "margin", width)];

it("docks panels only where the column keeps its room", () => {
  expect(shown(720)).toEqual([false, false]);
  expect(shown(999)).toEqual([false, false]);
  expect(shown(1000)).toEqual([true, false]);
  expect(shown(1199)).toEqual([true, false]);
  expect(shown(1200)).toEqual([true, true]);
});

it("keeps a closed panel closed until toggled again", () => {
  const closed = toggle(initial, "margin", 1440);
  expect(shown(1440, resize(closed, 1600))).toEqual([true, false]);
  expect(shown(1440, toggle(closed, "margin", 1440))).toEqual([true, true]);
});

it("opens a panel that cannot dock over the page, one at a time", () => {
  const list = toggle(initial, "list", 800);
  expect(list.over).toBe("list");
  expect(toggle(list, "margin", 800).over).toBe("margin");
  expect(toggle(list, "list", 800).over).toBe(null);
});

it("drops the overlay once the window is wide enough to dock it", () => {
  const over = toggle(initial, "margin", 1100);
  expect(resize(over, 1150).over).toBe("margin");
  expect(resize(over, 1200).over).toBe(null);
});
