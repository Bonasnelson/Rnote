// What the app's own shell remembers and can ask Windows for.
export type Tab = { path: string; cursor: number };
export type Saved = { tabs: Tab[]; active: string | null };
export type Recent = { path: string; available: boolean } & Partial<Saved>;

export type Shell = {
  /** Recent folders, newest first. */
  load(): Promise<Recent[]>;
  openFolder(path: string): Promise<void>;
  forgetFolder(path: string): Promise<void>;
  saveTabs(path: string, tabs: Tab[], active: string | null): Promise<void>;
  /** The folder the person picked, or null if they cancelled. */
  pickFolder(): Promise<string | null>;
};

/** Windows ignores letter case in paths. */
export const sameFolder = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** The last folder reopens, if it is still there. */
export const startFolder = (folders: readonly Recent[]) => (folders[0]?.available ? folders[0].path : null);

export function fakeShell(picked: string): Shell {
  let folders: Recent[] = [];
  const without = (path: string) => folders.filter((folder) => !sameFolder(folder.path, path));
  return {
    load: async () => [...folders],
    openFolder: async (path) => {
      const known = folders.find((folder) => sameFolder(folder.path, path));
      folders = [{ ...known, path, available: true }, ...without(path)];
    },
    saveTabs: async (path, tabs, active) =>
      void (folders = folders.map((f) => (sameFolder(f.path, path) ? { ...f, tabs, active } : f))),
    forgetFolder: async (path) => void (folders = without(path)),
    pickFolder: async () => picked,
  };
}
