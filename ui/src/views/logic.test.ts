import { expect, test } from "vitest";
import { title } from "../files/tree";
import { fromFilter, isView, nextSort, shownColumns, today, toFilter, viewName, viewTab, leads, linkTo, written, addMonths, dayNumber, dayText, monthWeeks } from "./logic";

test("a view tab is named without its prefix", () => {
  expect(isView(viewTab("Open tasks"))).toBe(true);
  expect(isView("work/view.md")).toBe(false);
  expect(viewName(viewTab("Open tasks"))).toBe("Open tasks");
  expect(title(viewTab("Open tasks"))).toBe("Open tasks");
});

test("a flat filter goes there and back", () => {
  const rows = [
    { property: "status", op: "equals", value: "doing" },
    { property: "due", op: "empty", value: "" },
  ] as const;
  const filter = toFilter("any", [...rows]);
  expect(filter).toEqual({ kind: "any", filters: [{ kind: "is", ...rows[0] }, { kind: "is", ...rows[1] }] });
  expect(fromFilter(filter)).toEqual({ match: "any", rows });
  expect(toFilter("all", [])).toBeNull();
  expect(fromFilter(null)).toEqual({ match: "all", rows: [] });
  expect(fromFilter({ kind: "is", ...rows[0] })).toEqual({ match: "all", rows: [rows[0]] });
});

test("a nested filter is not taken apart", () => {
  expect(fromFilter({ kind: "not", filter: { kind: "all", filters: [] } })).toBeNull();
  expect(fromFilter({ kind: "all", filters: [{ kind: "any", filters: [] }] })).toBeNull();
});

test("a column is sorted up, then down, then not", () => {
  const up = nextSort([{ property: "due", descending: true }], "status");
  expect(up).toEqual([{ property: "status", descending: false }]);
  const down = nextSort(up, "status");
  expect(down).toEqual([{ property: "status", descending: true }]);
  expect(nextSort(down, "status")).toEqual([]);
});

test("chosen columns come in their order, none chosen means all", () => {
  const properties = [{ name: "a" }, { name: "b" }];
  expect(shownColumns(properties, [])).toEqual(properties);
  expect(shownColumns(properties, ["B", "gone"])).toEqual([{ name: "b" }]);
});

test("today is the local day", () => {
  expect(today(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
});

test("reads the wiki links of a relation as written", () => {
  expect(written("[[P|the project]], [[dir/Q#part]]")).toEqual([
    { link: "[[P|the project]]", name: "P" },
    { link: "[[dir/Q#part]]", name: "dir/Q" },
  ]);
  expect(written("")).toEqual([]);
});

test("knows which note a written name means, and writes one that is exact", () => {
  expect(leads("p", "work/P.md")).toBe(true);
  expect(leads("work/P", "work/P.md")).toBe(true);
  expect(leads("home/P", "work/P.md")).toBe(false);
  expect(linkTo("work/P.md")).toBe("[[work/P]]");
  expect(linkTo("a#b.md")).toBeNull();
});

test("only a real date written as year, month and day has a day number", () => {
  expect(dayText(dayNumber("2026-03-01")! - 1)).toBe("2026-02-28");
  for (const bad of ["2026-02-30", "26-1-1", "soon", "", null, undefined]) expect(dayNumber(bad)).toBeNull();
});

test("a month is drawn in whole weeks from Monday", () => {
  const weeks = monthWeeks("2026-12");
  expect(weeks[0]![0]).toBe("2026-11-30");
  expect(weeks.at(-1)!.at(-1)).toBe("2027-01-03");
  expect(weeks.every((week) => week.length === 7)).toBe(true);
  expect(monthWeeks("2027-02")).toHaveLength(4);
});

test("months are counted across years", () => {
  expect(addMonths("2026-12", 1)).toBe("2027-01");
  expect(addMonths("2026-01", -1)).toBe("2025-12");
});
