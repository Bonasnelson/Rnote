// The saved views of the folder: read, changed, and written without overwriting anyone. No DOM.
import { get, writable } from "svelte/store";
import type { Dashboard } from "../../../contract/types/Dashboard";
import type { EngineError } from "../../../contract/types/EngineError";
import type { View } from "../../../contract/types/View";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";

export type Views = {
  status: "loading" | "ready" | "failed";
  views: View[];
  dashboards: Dashboard[];
  /** Why views.json could not be read. Nothing is written while it stands. */
  problem: string | null;
  /** views.json changed outside under a change made here. */
  conflict: boolean;
  /** Why the last read or write failed. */
  error: string | null;
};

export type ViewStore = ReturnType<typeof createViews>;

export function createViews(engine: Engine) {
  const state = writable<Views>({ status: "loading", views: [], dashboards: [], problem: null, conflict: false, error: null });
  const set = (changes: Partial<Views>) => state.update((now) => ({ ...now, ...changes }));
  let version = "";
  /** Dashboards changed here and not yet written. */
  let boards = false;
  let queue: Promise<unknown> = Promise.resolve();
  /** One read or write at a time, so each write knows the version it replaces. */
  function next<T>(run: () => Promise<T>): Promise<T> {
    const done = queue.then(run);
    queue = done.catch(() => {});
    return done;
  }

  async function read() {
    try {
      const list = await engine.call("views", {});
      version = list.version;
      boards = false;
      set({ status: "ready", views: list.views, dashboards: list.dashboards, problem: list.problem, conflict: false, error: null });
    } catch (error) {
      set({ status: "failed", error: reason(error) });
    }
  }

  /** Dashboards not changed here are not sent, so the engine keeps them as they are. */
  async function write(views: View[], dashboards: Dashboard[]): Promise<string | null> {
    try {
      const list = await engine.call("save_views", { views, ...(boards ? { dashboards } : {}), baseVersion: version });
      version = list.version;
      boards = false;
      set({ views: list.views, dashboards: list.dashboards, conflict: false, error: null });
      return null;
    } catch (thrown) {
      if ((thrown as EngineError).kind !== "conflict") {
        boards = false;
        return reason(thrown);
      }
      set({ views, dashboards, conflict: true });
      return null;
    }
  }

  /** Applies `edit` and writes. Null when done or waiting on the person, else why not. */
  const apply = (edit: (now: Views) => Partial<Pick<Views, "views" | "dashboards">>) =>
    next(async () => {
      const now = get(state);
      if (now.problem) return now.problem;
      if (now.status !== "ready") return now.error ?? "The views are not read yet.";
      const changed = edit(now);
      if (changed.dashboards) boards = true;
      const { views = now.views, dashboards = now.dashboards } = changed;
      if (now.conflict) {
        set({ views, dashboards });
        return null;
      }
      const failed = await write(views, dashboards);
      set({ error: failed });
      return failed;
    });

  return {
    state: { subscribe: state.subscribe },
    /** Also how a change made outside is noticed; an unanswered conflict is left to stand. */
    load: () => next(async () => void (get(state).conflict || (await read()))),
    change: (edit: (views: View[]) => View[]) => apply((now) => ({ views: edit(now.views) })),
    changeBoards: (edit: (dashboards: Dashboard[]) => Dashboard[]) => apply((now) => ({ dashboards: edit(now.dashboards) })),
    keepMine: () =>
      next(async () => {
        const mine = get(state);
        try {
          const list = await engine.call("views", {});
          if (list.problem) return set({ problem: list.problem, conflict: false });
          version = list.version;
        } catch (error) {
          return set({ error: reason(error) });
        }
        const failed = await write(mine.views, mine.dashboards);
        if (failed) set({ error: failed });
      }),
    useTheirs: () => next(read),
  };
}
