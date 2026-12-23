// What the app's own shell remembers and can ask Windows for.
export type Recent = { path: string; available: boolean };

export type Shell = {
  /** Recent folders, newest first. */
  load(): Promise<Recent[]>;
  openFolder(path: string): Promise<void>;
  forgetFolder(path: string): Promise<void>;
  /** The folder the person picked, or null if they cancelled. */
  pickFolder(): Promise<string | null>;
};

/** The last folder reopens, if it is still there. */
export const startFolder = (folders: readonly Recent[]) => (folders[0]?.available ? folders[0].path : null);

export function fakeShell(picked: string): Shell {
  let folders: Recent[] = [];
  const without = (path: string) => folders.filter((folder) => folder.path !== path);
  return {
    load: async () => [...folders],
    openFolder: async (path) => void (folders = [{ path, available: true }, ...without(path)]),
    forgetFolder: async (path) => void (folders = without(path)),
    pickFolder: async () => picked,
  };
}
