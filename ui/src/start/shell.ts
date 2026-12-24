// What the app's own shell remembers and can ask Windows for.
export type Tab = { path: string; cursor: number };
export type Saved = { tabs: Tab[]; active: string | null };
export type Recent = { path: string; available: boolean } & Partial<Saved>;

/** A note that has no file yet. */
export type Draft = { id: number; text: string; cursor: number };

export type Theme = "windows" | "light" | "dark";
/** How the app looks: its theme and the zoom of note text. */
export type Look = { theme: Theme; zoom: number };
export type TagColor = "blue" | "green" | "orange" | "red" | "pink" | "purple";
export type Session = Look & {
  /** Recent folders, newest first. */
  folders: Recent[];
  /** The colour picked for each tag, by its name in lower case. */
  tagColors: Record<string, TagColor>;
};

export type Shell = {
  load(): Promise<Session>;
  saveLook(look: Look): Promise<void>;
  setTagColor(name: string, color: TagColor): Promise<void>;
  openFolder(path: string): Promise<void>;
  setTitle(title: string): Promise<void>;
  forgetFolder(path: string): Promise<void>;
  saveTabs(path: string, tabs: Tab[], active: string | null): Promise<void>;
  /** The folder the person picked, or null if they cancelled. */
  pickFolder(): Promise<string | null>;
  loadDrafts(): Promise<Draft[]>;
  saveDrafts(drafts: Draft[]): Promise<void>;
  /** The file picked in the "Save as" box, which opens in `folder`; null if cancelled. */
  pickSave(folder: string | null): Promise<string | null>;
  /** Asks `ready` before the window closes; false keeps it open. Returns how to stop. */
  onClose(ready: () => Promise<boolean>): () => void;
};

/** The folder's own name. */
export const nameOf = (path: string) => path.split(/[\\/]/).filter(Boolean).pop() ?? path;

/** Windows ignores letter case in paths. */
export const sameFolder = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** The last folder reopens, if it is still there. */
export const startFolder = (folders: readonly Recent[]) => (folders[0]?.available ? folders[0].path : null);

export function fakeShell(picked: string) {
  let folders: Recent[] = [];
  let look: Look = { theme: "windows", zoom: 1 };
  let closing: (() => Promise<boolean>) | undefined;
  let shown = "";
  let drafts: Draft[] = [];
  let tagColors: Record<string, TagColor> = {};
  let saveAs: string | null = null;
  const without = (path: string) => folders.filter((folder) => !sameFolder(folder.path, path));
  return {
    onClose(ready) {
      closing = ready;
      return () => void (closing = undefined);
    },
    /** The person closes the window: true if it would close. */
    close: async () => (closing ? closing() : true),
    setTitle: async (title) => void (shown = title),
    title: () => shown,
    load: async () => ({ ...look, folders: [...folders], tagColors: { ...tagColors } }),
    setTagColor: async (name, color) => void (tagColors[name.toLowerCase()] = color),
    saveLook: async (next) => void (look = next),
    openFolder: async (path) => {
      const known = folders.find((folder) => sameFolder(folder.path, path));
      folders = [{ ...known, path, available: true }, ...without(path)];
    },
    saveTabs: async (path, tabs, active) =>
      void (folders = folders.map((f) => (sameFolder(f.path, path) ? { ...f, tabs, active } : f))),
    forgetFolder: async (path) => void (folders = without(path)),
    pickFolder: async () => picked,
    loadDrafts: async () => structuredClone(drafts),
    saveDrafts: async (next) => void (drafts = structuredClone(next)),
    pickSave: async (_folder) => saveAs,
    /** What the person picks in the next "Save as" box. */
    savesAs: (path: string | null) => void (saveAs = path),
  } satisfies Shell & { close(): Promise<boolean>; title(): string; savesAs(path: string | null): void };
}
