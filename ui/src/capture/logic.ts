/** The Markdown that shows the files in a note. */
export const embeds = (paths: string[]) => paths.map((path) => `![](${path})`).join("\n");

/** Dropped emails become notes; anything else is attached to the note on screen. */
export const byKind = (paths: string[]) => ({
  emails: paths.filter((path) => /\.eml$/i.test(path)),
  files: paths.filter((path) => !/\.eml$/i.test(path)),
});

export const clock = (ms: number) => `${Math.floor(ms / 60_000)}:${String(Math.floor(ms / 1000) % 60).padStart(2, "0")}`;

export function mediaProblem(error: unknown, device: "camera" | "microphone") {
  const name = (error as { name?: string } | null)?.name;
  if (name === "NotAllowedError") return `RNotes is not allowed to use the ${device}. Turn it on in Windows Settings, under Privacy & security.`;
  if (name === "NotFoundError") return `No ${device} was found.`;
  return `The ${device} could not start. Another program may be using it.`;
}
