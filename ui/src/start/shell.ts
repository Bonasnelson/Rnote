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
  /** Asks `ready` before the window closes; false keeps it open. Returns how to stop. */
  onClose(ready: () => Promise<boolean>): () => void;
};

/** Windows ignores letter case in paths. */
export const sameFolder = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** The last folder reopens, if it is still there. */
export const startFolder = (folders: readonly Recent[]) => (folders[0]?.available ? folders[0].path : null);

export function fakeShell(picked: string) {
  let folders: Recent[] = [];
  let closing: (() => Promise<boolean>) | undefined;
  const without = (path: string) => folders.filter((folder) => !sameFolder(folder.path, path));
  return {
    onClose(ready) {
      closing = ready;
      return () => void (closing = undefined);
    },
    /** The person closes the window: true if it would close. */
    close: async () => (closing ? closing() : true),
    load: async () => [...folders],
    openFolder: async (path) => {
      const known = folders.find((folder) => sameFolder(folder.path, path));
      folders = [{ ...known, path, available: true }, ...without(path)];
    },
    saveTabs: async (path, tabs, active) =>
      void (folders = folders.map((f) => (sameFolder(f.path, path) ? { ...f, tabs, active } : f))),
    forgetFolder: async (path) => void (folders = without(path)),
    pickFolder: async () => picked,
  } satisfies Shell & { close(): Promise<boolean> };
}
