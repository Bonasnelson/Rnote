// Which notes the quick switcher offers for what is typed, best first.
export type Offered = { path: string; name: string; folder: string };

/** Case and accents do not count. */
const plain = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export function rank(paths: readonly string[], query: string): Offered[] {
  const words = plain(query).split(/\s+/).filter(Boolean);
  return paths
    .flatMap((path) => {
      const whole = path.replace(/\.md$/i, "");
      const cut = whole.lastIndexOf("/");
      const note = { path, name: whole.slice(cut + 1), folder: whole.slice(0, Math.max(0, cut)) };
      const all = plain(whole);
      if (!words.every((word) => all.includes(word))) return [];
      const name = plain(note.name);
      const first = words[0] ?? "";
      // The name starts with it, a word of the name does, the name holds it all, or only the folder does.
      const score = name.startsWith(first) ? 0 : name.split(/[^\p{L}\p{N}]+/u).some((part) => part.startsWith(first)) ? 1 : words.every((word) => name.includes(word)) ? 2 : 3;
      return [{ note, score: words.length ? score : 0 }];
    })
    .sort((a, b) => a.score - b.score || a.note.name.localeCompare(b.note.name) || a.note.path.localeCompare(b.note.path))
    .map(({ note }) => note);
}
