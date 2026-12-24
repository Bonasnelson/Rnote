// The tags of all notes counted, a name in any case being one tag.
import type { NoteTags } from "../../../contract/types/NoteTags";
import type { TagColor } from "../start/shell";

/** Blue until one is picked. A tag may be called `constructor`, so only what was stored counts. */
export function colorOf(colors: Record<string, TagColor>, name: string): TagColor {
  const key = name.toLowerCase();
  return Object.hasOwn(colors, key) ? colors[key]! : "blue";
}

export type Tally = { key: string; name: string; count: number };

/** By name; each keeps the spelling met first. */
export function tally(notes: readonly NoteTags[]): Tally[] {
  const found = new Map<string, Tally>();
  for (const note of notes)
    for (const name of note.tags) {
      const key = name.toLowerCase();
      const one = found.get(key);
      if (one) one.count++;
      else found.set(key, { key, name, count: 1 });
    }
  return [...found.values()].sort((a, b) => a.name.localeCompare(b.name));
}

/** The paths of the notes with this tag. */
export const tagged = (notes: readonly NoteTags[], key: string) =>
  notes.filter((note) => note.tags.some((name) => name.toLowerCase() === key)).map((note) => note.path);

/** The chosen tag, or "" (all notes) once no note has it. */
export const stillThere = (chosen: string, tags: readonly Tally[]) => (tags.some((tag) => tag.key === chosen) ? chosen : "");
