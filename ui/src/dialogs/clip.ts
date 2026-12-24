import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";

export type Clip = {
  open: boolean;
  busy: boolean;
  url: string;
  problem: string;
  /** A note made after the dialog was closed, not opened yet. */
  made?: string;
};

/** One clip at a time. It goes on when its dialog closes, since the engine cannot be stopped. */
export function createClip(engine: Engine, onchange: (now: Clip) => void, onmade: (path: string, waiting: boolean) => void) {
  let now: Clip = { open: false, busy: false, url: "", problem: "" };
  const set = (next: Partial<Clip>) => onchange((now = { ...now, ...next }));
  return {
    show: () => set({ open: true }),
    hide: () => set({ open: false }),
    seen: () => set({ made: undefined }),
    async start(address: string, wholePage: boolean) {
      const url = address.trim();
      if (now.busy || !url) return;
      set({ busy: true, url, problem: "", made: undefined });
      try {
        const { path } = await engine.call("clip_page", { url, wholePage });
        // Someone who closed the dialog has moved on, so the note is not put in front of them.
        const waiting = now.open;
        set({ busy: false, open: false, url: "", made: waiting ? undefined : path });
        onmade(path, waiting);
      } catch (error) {
        set({ busy: false, problem: reason(error) });
      }
    },
  };
}
