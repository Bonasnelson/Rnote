// The automation rules of the folder, edited as a draft and written only on Save. No DOM.
import { get, writable } from "svelte/store";
import type { Automation } from "../../../contract/types/Automation";
import type { EngineError } from "../../../contract/types/EngineError";
import type { NoteType } from "../../../contract/types/NoteType";
import type { PropertyDef } from "../../../contract/types/PropertyDef";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";
import { sameName, worked } from "../types/logic";

export type Rules = {
  status: "loading" | "ready" | "failed";
  rules: Automation[];
  types: NoteType[];
  /** The draft differs from what was last read or written. */
  dirty: boolean;
  /** A rule that no longer fits, or why the file could not be read. */
  problem: string | null;
  /** The file could not be read, so nothing is written over it. */
  unreadable: boolean;
  /** The file changed outside under this draft. */
  conflict: boolean;
  error: string | null;
};

export type RuleStore = ReturnType<typeof createRules>;

/** The properties a rule may write: not the ones that are worked out. */
export const settable = (type: NoteType | undefined): PropertyDef[] => type?.properties.filter((one) => !worked(one.kind)) ?? [];

/** The value a property starts with in a new rule. */
export function startValue(property: PropertyDef) {
  if (property.kind === "status" || property.kind === "select") return property.options[0] ?? "";
  return property.kind === "checkbox" ? "true" : property.kind === "date" ? "today" : "";
}

/** A rule that can be saved as it is, or null while no type has a property to set. */
export function newRule(types: NoteType[], rules: Automation[]): Automation | null {
  const type = types.find((one) => settable(one).length);
  if (!type) return null;
  const first = settable(type)[0]!;
  let name = "rule";
  for (let n = 2; rules.some((one) => sameName(one.name, name)); n++) name = `rule ${n}`;
  return { name, note_type: type.name, trigger: { on: "created" }, set: [{ name: first.name, value: startValue(first) }] };
}

const empty: Rules = { status: "loading", rules: [], types: [], dirty: false, problem: null, unreadable: false, conflict: false, error: null };

export function createRules(engine: Engine) {
  const state = writable<Rules>(empty);
  const set = (changes: Partial<Rules>) => state.update((now) => ({ ...now, ...changes }));
  let folder: string | undefined;
  let version = "";
  let queue: Promise<unknown> = Promise.resolve();
  function next<T>(run: () => Promise<T>): Promise<T> {
    const done = queue.then(run);
    queue = done.catch(() => {});
    return done;
  }

  async function read() {
    try {
      const [list, types] = [await engine.call("automations", {}), await engine.call("note_types", {})];
      version = list.version;
      const unreadable = !!list.problem && !list.rules.length;
      set({ status: "ready", rules: list.rules, types: types.types, problem: list.problem, unreadable, dirty: false, conflict: false, error: null });
    } catch (error) {
      set({ status: "failed", error: reason(error) });
    }
  }

  async function write() {
    const { rules, unreadable, status } = get(state);
    if (status !== "ready" || unreadable) return;
    try {
      const list = await engine.call("save_automations", { rules, baseVersion: version });
      version = list.version;
      // Typed while it was on its way: the draft stays, to be saved next.
      if (get(state).rules === rules) set({ rules: list.rules, problem: list.problem, dirty: false, conflict: false, error: null });
      else set({ conflict: false, error: null });
    } catch (thrown) {
      if ((thrown as EngineError).kind === "conflict") set({ conflict: true, error: null });
      else set({ error: reason(thrown) });
    }
  }

  return {
    state: { subscribe: state.subscribe },
    /** Reads the file again, unless a draft of this folder is unsaved. The types are always read again. */
    load: (at: string) =>
      next(async () => {
        if (at !== folder) state.set(empty);
        folder = at;
        if (!get(state).dirty) return read();
        try {
          set({ types: (await engine.call("note_types", {})).types });
        } catch (error) {
          set({ error: reason(error) });
        }
      }),
    edit(change: (rules: Automation[]) => void) {
      const rules = structuredClone(get(state).rules);
      change(rules);
      set({ rules, dirty: true, error: null });
    },
    save: () => next(write),
    discard: () => next(read),
    keepMine: () =>
      next(async () => {
        try {
          const list = await engine.call("automations", {});
          if (list.problem && !list.rules.length) return set({ problem: list.problem, unreadable: true, conflict: false });
          version = list.version;
          set({ conflict: false });
        } catch (error) {
          return set({ error: reason(error) });
        }
        await write();
      }),
  };
}
