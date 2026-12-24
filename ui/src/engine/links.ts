// The interface's reading of links: the fake engine answers with it, and completion writes
// links with it. Follows crates/engine/src/links.rs; contract/scenarios holds both to the
// same answers.
import type { MatchLine } from "../../../contract/types/MatchLine";
import type { Resolved } from "../../../contract/types/Resolved";

export type Found = { target: string; at: MatchLine };

const blank = (text: string) => text.replace(/[^\n]/g, " ");

/** Every link in `text`, in order. Code and front matter hold none. */
export function findLinks(text: string): Found[] {
  // Blanked rather than cut, so that lines and columns stay where they were.
  const searched = text
    .replace(/^---\n(?:.*\n){0,198}?---(?=\n|$)/, blank)
    .replace(/(```|~~~)[\s\S]*?(?:\1|$)|`[^`\n]*`/g, blank)
    .split("\n");
  return text.split("\n").flatMap((line, i) =>
    [...searched[i]!.matchAll(/\[\[([^[\]\n]+)\]\]/g)].flatMap((match) => {
      const target = match[1]!.split("|")[0]!.replace(/\\$/, "").trim();
      const at = { line: i + 1, text: line, start: match.index, end: match.index + match[0].length };
      return target ? [{ target, at }] : [];
    }),
  );
}

const folderOf = (path: string) => path.slice(0, Math.max(0, path.lastIndexOf("/")));
const bare = (written: string) => written.trim().replace(/^\//, "").replace(/\.md$/i, "");

/** The name every link to one note shares. */
export function nameKey(target: string) {
  return bare(target.split("#")[0]!).split("/").pop()!.toLowerCase();
}

/** Where `target`, written in the note at `from`, leads. */
export function resolveLink(notes: string[], from: string, target: string): Resolved {
  const hash = target.indexOf("#");
  const written = (hash < 0 ? target : target.slice(0, hash)).trim();
  const after = hash < 0 ? "" : target.slice(hash + 1);
  const heading = after && !after.startsWith("^") ? after : null;
  const led = (status: Resolved["status"], path: string): Resolved => ({ target, status, path, heading });
  if (!written) return led("found", from);
  const fromTop = written.includes("/");
  const name = bare(written);
  const key = name.toLowerCase();
  const here = folderOf(from).toLowerCase();
  const rank = (path: string) => {
    const lower = path.toLowerCase();
    return [folderOf(lower) === here ? 0 : 1, [...lower].length, lower] as const;
  };
  const before = (a: string, b: string) => {
    const [x, y] = [rank(a), rank(b)];
    return x[0] - y[0] || x[1] - y[1] || (x[2] < y[2] ? -1 : 1);
  };
  const [found] = notes
    .filter((path) => {
      const stem = path.slice(0, -3).toLowerCase();
      return fromTop ? stem === key : stem.split("/").pop() === key;
    })
    .sort(before);
  if (found !== undefined) return led("found", found);
  // A file type, such as ".png". "Release 1.2" has none.
  if (/[^/]\.(?=[a-z0-9]*[a-z])[a-z0-9]{1,8}$/i.test(name)) return led("attachment", name);
  const folder = fromTop ? "" : folderOf(from);
  return led("missing", folder ? `${folder}/${name}.md` : `${name}.md`);
}
