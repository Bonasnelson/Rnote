import type { SavedSearch } from "../../../contract/types/SavedSearch";

/** Why a search cannot be saved under this name, or null. */
export function nameProblem(searches: SavedSearch[], name: string): string | null {
  const wanted = name.trim().toLowerCase();
  if (!wanted) return "Type a name.";
  return searches.some((one) => one.name.toLowerCase() === wanted) ? "A saved search already has this name." : null;
}
