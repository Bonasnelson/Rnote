// What the note type editor works out by itself. No DOM, no engine.
import type { Aggregate } from "../../../contract/types/Aggregate";
import type { NoteType } from "../../../contract/types/NoteType";
import type { PropertyDef } from "../../../contract/types/PropertyDef";
import type { PropertyKind } from "../../../contract/types/PropertyKind";

export const kinds: PropertyKind[] = ["text", "number", "date", "url", "checkbox", "status", "select", "relation", "rollup", "formula"];
export const aggregates: [Aggregate, string][] = [
  ["count", "count of notes"],
  ["sum", "sum"],
  ["average", "average"],
  ["min", "lowest"],
  ["max", "highest"],
  ["checked", "how many are ticked"],
  ["percent_checked", "percent ticked"],
];

export const sameName = (a: string | undefined, b: string) => a?.toLowerCase() === b.toLowerCase();
export const listed = (kind: PropertyKind) => kind === "status" || kind === "select";
export const worked = (kind: PropertyKind) => kind === "rollup" || kind === "formula";

/** The same property as another kind, without the settings that kind does not take. */
export function withKind(property: PropertyDef, kind: PropertyKind): PropertyDef {
  const options = listed(kind) ? property.options : [];
  return { name: property.name, kind, options, ...(kind === "rollup" ? { aggregate: "count" as const } : {}) };
}

/** What is saved: names and options without stray spaces or empty lines. */
export function clean(types: NoteType[]): NoteType[] {
  return types.map((type) => ({
    ...type,
    name: type.name.trim(),
    properties: type.properties.map((property) => ({
      ...property,
      name: property.name.trim(),
      options: property.options.map((option) => option.trim()).filter(Boolean),
      of: property.aggregate === "count" ? undefined : property.of,
    })),
  }));
}

/** The routes a rollup can follow: the type's relations, then those of other types that lead here. */
export function viaChoices(types: NoteType[], type: NoteType) {
  const own = type.properties
    .filter((p) => p.kind === "relation")
    .map((p) => ({ value: p.name, label: p.name, target: types.find((t) => sameName(p.target, t.name)) }));
  const back = types.flatMap((from) =>
    from.properties
      .filter((p) => p.kind === "relation" && sameName(p.target, type.name))
      .map((p) => ({ value: `${from.name}.${p.name}`, label: `${p.name} of ${from.name} (links here)`, target: from })),
  );
  return [...own, ...back];
}

export function ofChoices(target: NoteType | undefined, aggregate: Aggregate | undefined): string[] {
  const fitting: PropertyKind[] =
    aggregate === "sum" || aggregate === "average" ? ["number"] : aggregate === "min" || aggregate === "max" ? ["number", "date"] : ["checkbox"];
  return target?.properties.filter((p) => fitting.includes(p.kind)).map((p) => p.name) ?? [];
}
