import type { SaveState } from "../save/saver";

/** The count to show beside the state: "Not saved" already speaks for a single note on screen. */
export const countShown = (state: SaveState | "new" | undefined, failed: number) => (state === "failed" && failed === 1 ? 0 : failed);
