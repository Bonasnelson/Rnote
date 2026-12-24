import type { MatchLine } from "../../../contract/types/MatchLine";

/** How many characters are kept before the match. */
const LEAD = 24;

/** A matching line in three pieces: what leads to the match, the match, the rest. */
export function marked({ text, start, end }: MatchLine) {
  const lead = [...text.slice(0, start).trimStart()];
  const before = lead.length > LEAD ? `…${lead.slice(-LEAD).join("")}` : lead.join("");
  return { before, match: text.slice(start, end), after: text.slice(end) };
}
