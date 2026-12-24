// Which lines of a note answer a search. Follows crates/engine/src/search.rs;
// contract/scenarios holds both to the same answers.
import type { MatchLine } from "../../../contract/types/MatchLine";

const LINES = 5;

/** Lower case, a Latin letter without its accents; "" for an accent written on its own. */
function fold(c: string): string {
  if (/[\u0300-\u036f]/.test(c)) return "";
  const made = c.normalize("NFD");
  return (/^[a-z][\u0300-\u036f]+$/i.test(made) ? made[0]! : c).toLowerCase();
}

/** The folded text, and where in `text` each of its units comes from. */
function folded(text: string) {
  let out = "";
  const from: number[] = [];
  let at = 0;
  for (const c of text) {
    const plain = fold(c);
    for (let i = 0; i < plain.length; i++) from.push(at);
    out += plain;
    at += c.length;
  }
  return { out, from };
}

/** The first lines that hold a part, if every part of `query` is somewhere in `text`. */
export function searchLines(text: string, query: string): MatchLine[] | null {
  // Words, and quoted phrases whole; a quote left open runs to the end.
  const parts = query
    .split('"')
    .flatMap((piece, i) => (i % 2 ? [piece] : piece.split(/\s+/)))
    .filter((piece) => piece.trim())
    .map((piece) => folded(piece).out)
    .filter(Boolean);
  const found = new Set<string>();
  const lines: MatchLine[] = [];
  text.split("\n").forEach((line, i) => {
    const { out, from } = folded(line);
    let first: [number, number] | undefined;
    for (const part of parts) {
      const at = out.indexOf(part);
      if (at < 0) continue;
      found.add(part);
      if (!first || at < first[0]) first = [at, at + part.length];
    }
    if (first && lines.length < LINES) {
      lines.push({ line: i + 1, text: line, start: from[first[0]]!, end: from[first[1]] ?? line.length });
    }
  });
  return parts.length && parts.every((part) => found.has(part)) ? lines : null;
}
