// Which notes are open, in what order, and which one is shown.
import { draftId, draftName, isDraft } from "../drafts/drafts";
import { title } from "../files/tree";

export type Tabs = { paths: string[]; active: string | null };
export const none: Tabs = { paths: [], active: null };

export const open = (tabs: Tabs, path: string): Tabs => ({
  paths: tabs.paths.includes(path) ? tabs.paths : [...tabs.paths, path],
  active: path,
});

export function close(tabs: Tabs, path: string): Tabs {
  const at = tabs.paths.indexOf(path);
  if (at < 0) return tabs;
  const paths = tabs.paths.filter((p) => p !== path);
  return { paths, active: tabs.active === path ? (paths[at] ?? paths[at - 1] ?? null) : tabs.active };
}

export function cycle(tabs: Tabs, by: 1 | -1): Tabs {
  if (!tabs.active) return tabs;
  const count = tabs.paths.length;
  return { ...tabs, active: tabs.paths[(tabs.paths.indexOf(tabs.active) + by + count) % count]! };
}

export function move(tabs: Tabs, path: string, by: 1 | -1): Tabs {
  const at = tabs.paths.indexOf(path);
  const to = at + by;
  if (at < 0 || to < 0 || to >= tabs.paths.length) return tabs;
  const paths = [...tabs.paths];
  [paths[at], paths[to]] = [paths[to]!, paths[at]!];
  return { ...tabs, paths };
}

/** Dragging: `path` takes the place of the tab it is over. */
export function place(tabs: Tabs, path: string, over: string): Tabs {
  const at = tabs.paths.indexOf(path);
  const to = tabs.paths.indexOf(over);
  if (at < 0 || to < 0 || at === to) return tabs;
  const paths = tabs.paths.filter((p) => p !== path);
  paths.splice(to, 0, path);
  return { ...tabs, paths };
}

// "View theirs" shows a note as it is on disk, beside its own tab. No file name can hold a "|".
export const theirs = (path: string) => `${path}|theirs`;
export const isTheirs = (path: string) => path.endsWith("|theirs");
export const realPath = (path: string) => path.split("|")[0]!;

/** Says who a note is, whatever its path: a rename or the first save of a draft leaves it the same note. */
export function identities() {
  const ids = new Map<string, number>();
  let last = 0;
  const of = (path: string) => {
    const id = ids.get(path) ?? ++last;
    ids.set(path, id);
    return id;
  };
  return {
    of,
    moved(from: string, to: string) {
      const id = of(from);
      ids.delete(from);
      ids.set(to, id);
    },
  };
}

/** Tab names; two notes of one name also say which folder each is in. */
export function labels(paths: readonly string[]) {
  const name = (path: string) =>
    isDraft(path) ? draftName(draftId(path)) : title(realPath(path)) + (isTheirs(path) ? " (theirs)" : "");
  const names = paths.map((path) => name(path).toLowerCase());
  return paths.map((path, i) => {
    const same = names.indexOf(names[i]!) !== names.lastIndexOf(names[i]!);
    const parent = path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"), 0));
    return { path, name: name(path), folder: same && !isDraft(path) ? parent || "Notes folder" : "" };
  });
}
