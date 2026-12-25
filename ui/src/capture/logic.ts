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

/** One pen stroke, in CSS pixels from the top left of the pad. */
export type Stroke = [number, number][];

export const inPad = (value: number) => Math.min(20_000, Math.max(0, Math.round(value * 10) / 10));

/** Whether one more point, in a new stroke if `starting`, is still within what the engine takes. */
export const fits = (strokes: Stroke[], starting: boolean) =>
  strokes.length + (starting ? 1 : 0) <= 2000 && strokes.reduce((points, stroke) => points + stroke.length, 0) < 100_000;

const mp4 = "audio/mp4;codecs=mp4a.40.2";
/** MP4 where the browser can record it: its WebM has no length, so it cannot be sought. */
export const recordAs = (supported: (type: string) => boolean): MediaRecorderOptions => (supported(mp4) ? { mimeType: mp4 } : {});

/** A camera can report a 2 by 2 placeholder, which would be saved as a blank photo. */
export const hasPicture = (width: number) => width > 2;

/** The path in the folder of a file shown from `address`. */
export const pdfPath = (address: string) => decodeURIComponent(new URL(address).pathname.slice(1));

/** Where the file at `path` in the folder is shown from, by the address of another one. */
export const pdfAddress = (address: string, path: string) => new URL(`/${path.split("/").map(encodeURIComponent).join("/")}`, address).href;
