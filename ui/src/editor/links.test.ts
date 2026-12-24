import { describe, expect, it, vi } from "vitest";
import type { Resolved } from "../../../contract/types/Resolved";
import { marks } from "./decorate";
import { followAt, headingLine, linkAt, linkAnswers, linking, lookUp, wikilinks, type Followed } from "./links";
import { createState } from "./state";

const text = "[[Found]] [[Missing|two]] [[Pic.png]] `[[code]]`\n![[Part#^b1]]";
const to = (target: string, status: Resolved["status"]): [string, Resolved] => [
  target,
  { target, status, path: `${target}.md`, heading: null },
];

/** The class of each link's words, all of them shown. */
function classes(state: ReturnType<typeof createState>) {
  const out: Record<string, string> = {};
  const all = state.update({ selection: { anchor: 0, head: state.doc.length } }).state;
  marks(all).between(0, state.doc.length, (from, end, deco) => {
    if (deco.spec.class.includes("cm-wikilink")) out[state.sliceDoc(from, end)] = deco.spec.class;
  });
  return out;
}

describe("links in the note", () => {
  it("finds targets without alias, outside code, and marks embeds", () => {
    expect(wikilinks(createState(text)).map((l) => [l.target, l.embed])).toEqual([
      ["Found", false],
      ["Missing", false],
      ["Pic.png", false],
      ["Part#^b1", true],
    ]);
    expect(linkAt(createState(text), 12)?.target).toBe("Missing");
    expect(linkAt(createState(text), 9)?.target).toBe("Found");
    expect(linkAt(createState("a [[b]]"), 0)).toBeUndefined();
  });

  it("shows uncounted, found and missing links apart", () => {
    const state = createState(text, linking({ ask: vi.fn(), follow: vi.fn() }));
    expect(classes(state)["Found"]).toBe("cm-wikilink");
    const known = state.update({ effects: linkAnswers.of(new Map([to("Found", "found"), to("Missing", "missing")])) }).state;
    expect(classes(known)).toMatchObject({
      Found: "cm-wikilink cm-found",
      "Missing|two": "cm-wikilink cm-missing",
      "Pic.png": "cm-wikilink",
    });
  });

  it("asks for each target once and takes nothing from an unready answer", async () => {
    const state = createState("[[A]] [[A]] [[B]]");
    const ask = vi.fn(async () => ({ state: "ready" as const, value: [to("A", "missing")[1]] }));
    expect([...(await lookUp(state, ask))!.keys()]).toEqual(["A"]);
    expect(ask).toHaveBeenCalledWith(["A", "B"]);
    expect((await lookUp(state, async () => ({ state: "counting" })))!.size).toBe(0);
    expect((await lookUp(state, () => Promise.reject(new Error("x"))))!.size).toBe(0);
    expect(await lookUp(createState("no links"), ask)).toBeUndefined();
  });

  it("follows only a link under the caret", () => {
    const follow = vi.fn<(link: Followed) => void>();
    const state = createState("x ![[A#h|b]]");
    expect(followAt(state, 0, follow)).toBe(false);
    expect(follow).not.toHaveBeenCalled();
    expect(followAt(state, 6, follow)).toBe(true);
    expect(follow).toHaveBeenCalledWith({ target: "A#h", embed: true });
  });

  it("finds a heading outside code, without case", () => {
    const doc = createState("# One\n```\n## Two\n```\n## Two ##\n").doc.toString();
    expect(headingLine(doc, "two")).toBe(5);
    expect(headingLine(doc, "One")).toBe(1);
    expect(headingLine(doc, "Three")).toBeUndefined();
  });
});
