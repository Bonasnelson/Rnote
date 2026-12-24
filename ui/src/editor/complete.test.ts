import { CompletionContext } from "@codemirror/autocomplete";
import type { EditorState, TransactionSpec } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { describe, expect, it } from "vitest";
import { linkSource } from "./complete";
import { createState } from "./state";

const note = (path: string) => ({ path, name: path.split("/").pop()!.slice(0, -3) });

/** The list offered with the caret at `|`. */
async function offered(marked: string, paths: string[], from = "a.md") {
  const caret = marked.lastIndexOf("|");
  const state = createState(marked.slice(0, caret) + marked.slice(caret + 1)).update({ selection: { anchor: caret } }).state;
  const source = linkSource(async () => ({ from, notes: paths.map(note) }));
  return { state, result: await source(new CompletionContext(state, caret, false)) };
}

const labels = async (marked: string, paths: string[]) =>
  (await offered(marked, paths)).result?.options.map((option) => option.label) ?? null;

/** The text and caret after choosing the option in `folder` ("" for the top). */
async function choose(marked: string, paths: string[], from: string, folder = "") {
  const { state, result } = await offered(marked, paths, from);
  const option = result!.options.find((o) => (o.detail ?? "") === folder)!;
  let now: EditorState = state;
  const view = { state, dispatch: (spec: TransactionSpec) => (now = now.update(spec).state) } as unknown as EditorView;
  (option.apply as (v: EditorView, c: typeof option, from: number, to: number) => void)(
    view,
    option,
    result!.from,
    state.selection.main.head,
  );
  const text = now.doc.toString();
  const head = now.selection.main.head;
  return `${text.slice(0, head)}|${text.slice(head)}`;
}

describe("completion after [[", () => {
  const paths = ["Field notes.md", "Journal/field-day.md", "Projects/RNotes.md"];

  it("matches the start of any word of a name, without case", async () => {
    expect(await labels("[[NO|", paths)).toEqual(["Field notes"]);
    expect(await labels("[[day|", paths)).toEqual(["field-day"]);
    expect(await labels("[[field no|", paths)).toEqual(["Field notes"]);
    expect(await labels("[[otes|", paths)).toEqual(["No note named “otes”. Close with ]] and follow it to create it."]);
  });

  it("closes the link when no note has the name", async () => {
    expect(await choose("[[new idea|", paths, "a.md")).toBe("[[new idea]]|");
    expect(await labels("[[|", [])).toEqual([]);
  });

  it("lists names that start with the text first, with their folder", async () => {
    const { result } = await offered("[[n|", ["Old news.md", "Journal/Nuts.md"]);
    expect(result!.options.map((o) => [o.label, o.detail])).toEqual([["Nuts", "Journal"], ["Old news", undefined]]);
  });

  it("offers nothing outside an open link", async () => {
    for (const marked of ["[x|", "[[Field|x|", "[[Field#|", "[[a]] b|", "`[[|`", "```\n[[|\n```", "---\nup: [[|\n---\n"])
      expect(await labels(marked, paths), marked).toBeNull();
  });

  it("leaves out a name that a link cannot hold", async () => {
    expect(await labels("[[|", ["a#b.md", "c[1].md", "ok.md"])).toEqual(["ok"]);
  });

  it("writes the name and closes the link, with the caret after it", async () => {
    expect(await choose("see [[fi|", ["Field notes.md"], "a.md")).toBe("see [[Field notes]]|");
    expect(await choose("[[fi|]] x", ["Field notes.md"], "a.md")).toBe("[[Field notes]]| x");
  });

  it("writes the folder when the name alone would reach another note", async () => {
    const two = ["Plan.md", "Work/Plan.md"];
    expect(await choose("[[pl|", two, "Work/a.md", "Work")).toBe("[[Plan]]|");
    expect(await choose("[[pl|", two, "Work/a.md")).toBe("[[/Plan]]|");
    expect(await choose("[[pl|", two, "a.md")).toBe("[[Plan]]|");
    expect(await choose("[[pl|", two, "a.md", "Work")).toBe("[[Work/Plan]]|");
  });
});
