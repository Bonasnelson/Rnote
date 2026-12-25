import { expect, it } from "vitest";
import type { NoteType } from "../../../contract/types/NoteType";
import type { PropertyDef } from "../../../contract/types/PropertyDef";
import { clean, ofChoices, viaChoices, withKind } from "./logic";

const property = (name: string, kind: PropertyDef["kind"], more: Partial<PropertyDef> = {}): PropertyDef => ({ name, kind, options: [], ...more });
const project: NoteType = { name: "project", template: "", properties: [property("points", "number"), property("due", "date")] };
const job: NoteType = { name: "job", template: "", properties: [property("project", "relation", { target: "Project" }), property("done", "checkbox")] };

it("drops the settings a new kind does not take", () => {
  const status = property("state", "status", { options: ["a"] });
  expect(withKind(status, "select").options).toEqual(["a"]);
  expect(withKind(property("p", "relation", { target: "job" }), "text")).toEqual({ name: "p", kind: "text", options: [] });
  expect(withKind(status, "rollup")).toEqual({ name: "state", kind: "rollup", options: [], aggregate: "count" });
});

it("saves names and options trimmed, without empty options, and a count without a property", () => {
  const rough: NoteType = {
    name: " job ",
    template: " kept \n",
    properties: [property(" state ", "status", { options: ["a ", "", " b"] }), property("n", "rollup", { via: "x", of: "points", aggregate: "count" })],
  };
  const [saved] = clean([rough]);
  expect(saved.name).toBe("job");
  expect(saved.template).toBe(" kept \n");
  expect(saved.properties[0]).toEqual({ name: "state", kind: "status", options: ["a", "b"] });
  expect(saved.properties[1].of).toBeUndefined();
});

it("offers a type's relations and those that lead to it as rollup routes", () => {
  expect(viaChoices([project, job], job).map((one) => one.value)).toEqual(["project"]);
  expect(viaChoices([project, job], project).map((one) => [one.value, one.target?.name])).toEqual([["job.project", "job"]]);
});

it("offers only the properties an aggregate can work with", () => {
  expect(ofChoices(project, "sum")).toEqual(["points"]);
  expect(ofChoices(project, "max")).toEqual(["points", "due"]);
  expect(ofChoices(job, "percent_checked")).toEqual(["done"]);
  expect(ofChoices(undefined, "sum")).toEqual([]);
});
