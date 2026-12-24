import { expect, test } from "vitest";
import type { Choice, Question } from "../dialogs/leave";
import type { Engine } from "../engine/engine";
import { createFake } from "../engine/fake";
import { deleteNote, renameNote } from "./change";

/** A folder of made-up notes, the answers the person will give, and what happened. */
function setup({ answers = [] as Choice[], typed = [] as string[], unsaved = [] as string[], wait = true } = {}) {
  const fake = createFake({
    "A.md": "alpha\n",
    "B.md": "see [[A]]\n",
    "sub/C.md": "[[A|first]]\n",
    "Alone.md": "nothing\n",
  });
  const asked: Question[] = [];
  const log: string[] = [];
  const under: (string | null)[] = [];
  const engine: Engine = {
    on: fake.on,
    call(command, args) {
      if (command === "delete_note" || command === "rename_note") log.push(command);
      return fake.call(command, args);
    },
  };
  const acting = {
    engine,
    ask: async (question: Question) => {
      asked.push(question);
      return answers.shift() ?? "cancel";
    },
    askName: async (_current: string, check: (name: string) => Promise<string | null>) => {
      for (const name of typed) {
        under.push(await check(name));
      }
    },
    counting: async () => {
      log.push("counting");
      if (wait) fake.indexAs({ state: "ready", skipped: 0 });
      return wait;
    },
    hold: (paths: string[]) => log.push(`hold ${paths.join(",")}`),
    saved: async (path: string) => {
      log.push(`save ${path}`);
      return !unsaved.includes(path);
    },
    deleted: (path: string) => void log.push(`deleted ${path}`),
    renamed: async (from: string, done: { path: string }) => void log.push(`renamed ${from} ${done.path}`),
  };
  const notes = async () => (await fake.call("note_names", {})).map((note) => note.path).sort();
  const read = async (path: string) => (await fake.call("read_note", { path })).text;
  return { fake, acting, asked, log, under, notes, read };
}

test("delete asks with the number of linking notes, then saves before deleting", async () => {
  const { acting, asked, log, notes } = setup({ answers: ["delete"] });
  await deleteNote("A.md", acting);
  expect(asked).toEqual([
    {
      heading: "Delete “A”?",
      body: "It goes to the Recycle Bin. 2 notes link to it; those links will show as missing.",
      choices: [{ id: "delete", label: "Move to Recycle Bin" }, { id: "cancel", label: "Cancel" }],
      focus: "cancel",
    },
  ]);
  expect(log).toEqual(["hold A.md", "save A.md", "delete_note", "deleted A.md", "hold "]);
  expect(await notes()).not.toContain("A.md");
});

test("a cancelled delete touches nothing", async () => {
  const { acting, asked, log, notes } = setup();
  await deleteNote("Alone.md", acting);
  expect(asked[0]!.body).toBe("It goes to the Recycle Bin.");
  expect(log).toEqual(["hold "]);
  expect(await notes()).toContain("Alone.md");
});

test("a note that cannot be saved is not deleted", async () => {
  const { acting, asked, log, notes } = setup({ answers: ["delete"], unsaved: ["A.md"] });
  await deleteNote("A.md", acting);
  expect(asked[1]).toMatchObject({ heading: "Can't delete “A”", body: "It is not saved. Nothing was deleted." });
  expect(log).not.toContain("delete_note");
  expect(await notes()).toContain("A.md");
});

test("without a Recycle Bin the note stays and that is said", async () => {
  const { fake, acting, asked, log } = setup({ answers: ["delete"] });
  fake.fail("delete_note", { kind: "recycle_bin_unavailable" });
  await deleteNote("Alone.md", acting);
  expect(asked[1]!.body).toBe("The Recycle Bin is not available for this folder. Nothing was deleted.");
  expect(log).not.toContain("deleted Alone.md");
});

test("delete waits while links are counted, and giving up deletes nothing", async () => {
  const { fake, acting, asked, log } = setup({ wait: false });
  fake.indexAs({ state: "counting", done: 0, total: 4 });
  await deleteNote("A.md", acting);
  expect(asked).toEqual([]);
  expect(log).toEqual(["counting", "hold "]);
});

test("delete still works when links could not be counted", async () => {
  const { fake, acting, asked, log } = setup({ answers: ["delete"] });
  fake.indexAs({ state: "failed", reason: "broken" });
  await deleteNote("A.md", acting);
  expect(asked[0]!.body).toBe("It goes to the Recycle Bin. Links could not be counted.");
  expect(log).toContain("deleted A.md");
});

test("rename saves every affected note while typing in them waits", async () => {
  const { acting, asked, log, read } = setup({ answers: ["rename"], typed: ["Z"] });
  await renameNote("A.md", acting);
  expect(asked).toEqual([
    {
      heading: "Rename to “Z”?",
      body: "2 notes that link to it will be updated.",
      choices: [{ id: "rename", label: "Rename and update links" }, { id: "cancel", label: "Cancel" }],
      focus: "rename",
    },
  ]);
  expect(log).toEqual([
    "hold A.md,B.md,sub/C.md",
    "save A.md",
    "save B.md",
    "save sub/C.md",
    "rename_note",
    "renamed A.md Z.md",
    "hold ",
  ]);
  expect(await read("B.md")).toBe("see [[Z]]\n");
});

test("one unsaved linking note stops the whole rename", async () => {
  const { acting, asked, log, read } = setup({ answers: ["rename"], typed: ["Z"], unsaved: ["B.md"] });
  await renameNote("A.md", acting);
  expect(asked[1]).toMatchObject({ heading: "Can't rename “A”", body: "“B” is not saved. Nothing was renamed." });
  expect(log).not.toContain("rename_note");
  expect(log.at(-1)).toBe("hold ");
  expect(await read("B.md")).toBe("see [[A]]\n");
});

test("a note nothing links to is renamed without a question", async () => {
  const { acting, asked, log } = setup({ typed: ["Still alone"] });
  await renameNote("Alone.md", acting);
  expect(asked).toEqual([]);
  expect(log).toContain("renamed Alone.md Still alone.md");
});

test("a name that cannot be used is said under the field", async () => {
  const { acting, under, log } = setup({ typed: ["", "B", "a/b", "what?", "Alone"] });
  await renameNote("Alone.md", acting);
  expect(under).toEqual([
    "Type a name.",
    "“B” already exists.",
    "A file name cannot contain “/”.",
    "A file name cannot contain “?”.",
    null,
  ]);
  // The name it already has: nothing to do.
  expect(log).toEqual([]);
});

test("notes that could not be updated are named", async () => {
  const { fake, acting, asked } = setup({ answers: ["rename"], typed: ["Z"] });
  fake.readOnly("B.md", "attribute");
  await renameNote("A.md", acting);
  expect(asked[1]).toEqual({
    heading: "Renamed to “Z”",
    body: "1 note updated. Not updated: “B” (read-only).",
    choices: [{ id: "close", label: "Close" }],
    focus: "close",
  });
});

test("rename is refused when links could not be counted", async () => {
  const { fake, acting, asked, log } = setup({ typed: ["Z"] });
  fake.indexAs({ state: "failed", reason: "The index is broken." });
  await renameNote("A.md", acting);
  expect(asked[0]).toMatchObject({ heading: "Can't rename “A”", body: "Links could not be counted. The index is broken." });
  expect(log).not.toContain("rename_note");
});
