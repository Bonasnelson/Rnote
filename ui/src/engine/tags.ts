// The interface's reading of tags: the `tags` entry in a note's front matter. Follows
// crates/engine/src/tags.rs; contract/scenarios holds both to the same answers.

export type Item = { name: string; from: number; to: number };
export type Entry = {
  form: "block" | "flow" | "plain";
  /** The start of the key's line and the end of the entry's last line. */
  from: number;
  to: number;
  /** What follows the key on its line. */
  valueFrom: number;
  valueTo: number;
  /** A block item spans its line, a flow item what is between the commas. */
  items: Item[];
  /** Before the dash of a block item. */
  indent: string;
};
export type Parsed = {
  /** Each once whatever its case. */
  tags: string[];
  /** Where the closing `---` starts, or -1 without front matter; and where the front matter ends. */
  close: number;
  end: number;
  entry?: Entry;
};

export const isName = (name: string) => /^[\p{Alphabetic}\p{N}_/-]+$/u.test(name) && !/^\p{N}+$/u.test(name);

function nameOf(written: string): string | null {
  const text = written.trim();
  const quoted = /^(["'])([^]*)\1$/.exec(text);
  const name = quoted ? quoted[2]!.replace(/^#/, "") : text;
  return isName(name) ? name : null;
}

/** Null if the entry is written in a form that is not understood. */
export function parseTags(text: string): Parsed | null {
  const front = /^---\n(?:[^\n]*\n){0,198}?---(?:\n|$)/.exec(text)?.[0];
  if (!front) return { tags: [], close: -1, end: 0 };
  const lines = front.replace(/\n$/, "").split("\n").slice(1, -1);
  let offset = 4;
  const starts = lines.map((line) => {
    const start = offset;
    offset += line.length + 1;
    return start;
  });
  const found = { close: offset, end: front.length };
  const keys = lines.flatMap((line, i) => (/^tags:(?=[ \t]|$)/i.test(line) ? [i] : []));
  if (keys.length === 0) return { tags: [], ...found };
  if (keys.length > 1) return null;

  const at = keys[0]!;
  const line = lines[at]!;
  const from = starts[at]!;
  const value = line.slice(5).trim();
  const valueFrom = from + (value ? line.indexOf(value, 5) : 5);
  const valueTo = valueFrom + value.length;
  let form: Entry["form"] = "plain";
  let to = from + line.length;
  let indent = "";
  let written: { text: string; from: number; to: number }[] = [];
  let next = at + 1;
  if (!value) {
    form = "block";
    for (; next < lines.length; next++) {
      const item = lines[next]!;
      const body = item.trimStart();
      const before = item.slice(0, item.length - body.length);
      if (!body.startsWith("- ") || (written.length > 0 && before !== indent)) break;
      indent = before;
      to = starts[next]! + item.length;
      written.push({ text: body.slice(2), from: starts[next]!, to });
    }
  } else if (value.startsWith("[")) {
    if (!value.endsWith("]")) return null;
    form = "flow";
    if (value.slice(1, -1).trim()) {
      let start = valueFrom + 1;
      written = value
        .slice(1, -1)
        .split(",")
        .map((segment) => {
          const item = { text: segment, from: start, to: start + segment.length };
          start = item.to + 1;
          return item;
        });
    }
  } else if (value !== "~" && value !== "null") {
    written = [{ text: value, from: valueFrom, to: valueTo }];
  }
  // Whatever the entry still goes on with has not been understood.
  const more = lines.slice(next).find((rest) => rest.trim() && !rest.trim().startsWith("#"));
  if (more !== undefined && /^[ \t-]/.test(more)) return null;

  const items: Item[] = [];
  const tags = new Map<string, string>();
  for (const item of written) {
    const name = nameOf(item.text);
    if (name === null) return null;
    items.push({ name, from: item.from, to: item.to });
    if (!tags.has(name.toLowerCase())) tags.set(name.toLowerCase(), name);
  }
  return { tags: [...tags.values()], ...found, entry: { form, from, to, valueFrom, valueTo, items, indent } };
}

export function readTags(text: string): { tags: string[]; editable: boolean } {
  const parsed = parseTags(text);
  return { tags: parsed?.tags ?? [], editable: parsed !== null };
}
