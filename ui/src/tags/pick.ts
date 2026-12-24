// What the "Add tag" box offers for what has been typed.
import { nameError } from "../editor/tags";

export type Choices = {
  /** Known tags the note does not have, narrowed by what is typed. */
  tags: string[];
  /** The known tag typed out in full. */
  match: string | null;
  /** The typed name, if it would be a new tag. */
  create: string | null;
  error: string | null;
};

export function pickChoices(known: string[], on: string[], typed: string): Choices {
  const name = typed.trim().replace(/^#/, "");
  const find = name.toLowerCase();
  const taken = new Set(on.map((tag) => tag.toLowerCase()));
  const offered = new Map<string, string>();
  for (const tag of known) {
    const key = tag.toLowerCase();
    if (!taken.has(key) && !offered.has(key)) offered.set(key, tag);
  }
  const tags = [...offered.values()].filter((tag) => tag.toLowerCase().includes(find)).sort((a, b) => a.localeCompare(b));
  const match = offered.get(find) ?? null;
  const error = !name ? null : taken.has(find) ? "This note already has that tag." : match ? null : nameError(name);
  return { tags: taken.has(find) ? [] : tags, match, create: name && !error && !match ? name : null, error };
}
