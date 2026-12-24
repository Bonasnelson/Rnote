// One test per row of "Problems with a note" in docs/ux-flows.md.
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createFake } from "../engine/fake";
import { createSaver } from "../save/saver";
import { bar, theirsBar, withoutCopies } from "./bars";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const wait = (ms: number) => vi.advanceTimersByTimeAsync(ms);

async function setup() {
  const fake = createFake({ "a.md": "one\n", "b.md": "bee\n" });
  const shown: string[] = [];
  const saver = createSaver(fake, { changed: () => {}, reloaded: (_, note) => shown.push(note.text) });
  const open = async (path: string) => {
    const note = await fake.call("read_note", { path });
    saver.opened(note);
    return note;
  };
  await open("a.md");
  await open("b.md");
  return {
    fake,
    saver,
    shown,
    open,
    read: async (path: string) => (await fake.call("read_note", { path })).text,
    kept: async () => (await fake.call("list_recovery", {})).map((copy) => copy.text),
    shows: (path = "a.md") => bar(saver.problem(path)),
    actions: (path = "a.md") => bar(saver.problem(path))?.actions,
    /** Puts a text in the editor, which reports it back like typing. */
    put: (text: string) => saver.edited("a.md", text),
  };
}

it("save_failed", async () => {
  const { saver, fake, read, shows, actions } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  await wait(1000);
  expect(shows()?.text).toBe("Not saved. The disk is full. Your text is still here.");
  expect(shows()?.failure).toBe(true);
  expect(actions()).toEqual(["retry", "save_copy", "copy_all"]);
  fake.fail("save_note", null);
  await saver.save("a.md");
  expect(await read("a.md")).toBe("two\n");
  expect(shows()).toBeUndefined();
});

it("save_a_copy_failed", async () => {
  const { saver, fake, read, kept, shows, actions } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  fake.fail("save_copy", { kind: "disk_full" });
  saver.edited("a.md", "two\n");
  await wait(1000);
  expect(await saver.saveCopy("a.md")).toBeNull();
  expect(shows()?.text).toBe("No copy saved. The disk is full. Your text is kept for recovery.");
  expect(shows()?.failure).toBe(true);
  expect(actions()).toEqual(["retry_copy", "copy_all"]);
  expect(await kept()).toEqual(["two\n"]);
  fake.fail("save_copy", null);
  expect(await saver.saveCopy("a.md")).toBe("a (my copy).md");
  expect(await read("a (my copy).md")).toBe("two\n");
  expect(shows("a (my copy).md")).toBeUndefined();
  expect([...saver.failed()]).toEqual([]);
  expect(await kept()).toEqual([]);
});

it("changed_outside_without_edits_reloads", async () => {
  const { saver, fake, shown, shows, actions } = await setup();
  fake.write("a.md", "theirs\n");
  await wait(0);
  expect(shown).toEqual(["theirs\n"]);
  expect(shows()?.text).toBe("Reloaded. Another program changed this note.");
  expect(actions()).toEqual(["dismiss"]);
  saver.dismiss("a.md");
  expect(shows()).toBeUndefined();
  // The next edit builds on their version.
  saver.edited("a.md", "mine\n");
  expect(await saver.save("a.md")).toBe(true);
});

it("changed_outside_with_unsaved_edits_overwrites_nothing", async () => {
  const { saver, fake, read, kept, shows, actions } = await setup();
  saver.edited("a.md", "mine\n");
  fake.write("a.md", "theirs\n");
  await wait(0);
  expect(shows()?.text).toBe("Another program changed this note. You also have unsaved edits.");
  // The choices that lose nothing come first, and each has its own line.
  expect(actions()).toEqual(["keep_both", "view_theirs", "use_theirs", "keep_mine"]);
  expect(shows()?.hint).toEqual([
    "Keep both saves your text as a copy.",
    "View theirs opens their version, read only.",
    "Use theirs replaces your text; Ctrl+Z brings yours back.",
    "Keep mine replaces the file.",
  ]);
  expect(shows()?.failure).toBeUndefined();
  // Typing goes on, and autosave stays off until the bar is answered.
  saver.edited("a.md", "mine too\n");
  await wait(15000);
  expect(await read("a.md")).toBe("theirs\n");
  expect(await kept()).toEqual(["mine too\n"]);

  await saver.keepMine("a.md");
  expect(await read("a.md")).toBe("mine too\n");
  expect(shows()).toBeUndefined();
});

it("use_theirs_replaces_the_text_and_keep_both_keeps_both", async () => {
  const { saver, fake, read, kept, put, shows } = await setup();
  saver.edited("a.md", "mine\n");
  fake.write("a.md", "theirs\n");
  await wait(0);
  const editor: string[] = [];
  await saver.useTheirs("a.md", (text) => (editor.push(text), put(text)));
  expect(editor).toEqual(["theirs\n"]);
  expect(saver.state("a.md")).toBe("saved");
  expect(await kept()).toEqual([]);
  expect(shows()).toBeUndefined();

  saver.edited("a.md", "mine\n");
  fake.write("a.md", "theirs again\n");
  await wait(0);
  expect(await saver.saveCopy("a.md")).toBe("a (my copy).md");
  expect([await read("a.md"), await read("a (my copy).md")]).toEqual(["theirs again\n", "mine\n"]);
  // The tab has moved: what is typed next goes to the copy.
  saver.edited("a (my copy).md", "mine more\n");
  await wait(1000);
  expect(await read("a (my copy).md")).toBe("mine more\n");
});

it("moved_or_deleted_outside", async () => {
  const { saver, fake, read, shows, actions } = await setup();
  fake.remove("a.md");
  await wait(0);
  expect(shows()?.text).toBe("This note was moved or deleted outside RNotes. Your text is still here.");
  expect(actions()).toEqual(["save_again", "close"]);
  expect([...saver.failed()]).toEqual(["a.md"]);
  await saver.saveAgain("a.md");
  expect(await read("a.md")).toBe("one\n");
  expect(shows()).toBeUndefined();
});

it("read_only", async () => {
  const { saver, fake, open, shows, actions } = await setup();
  fake.readOnly("b.md", "attribute");
  await open("b.md");
  expect(shows("b.md")?.text).toBe("Read only. The file is marked read-only.");
  expect(actions("b.md")).toEqual(["dismiss"]);
  saver.dismiss("b.md");
  expect(shows("b.md")).toBeUndefined();
});

it("after_a_crash", async () => {
  const { saver, fake, open, read, kept, put, shows, actions } = await setup();
  const note = await open("a.md");
  const copy = { path: "a.md", text: "restored\n", baseVersion: note.version };
  await fake.call("keep_unsaved", { ...copy, edit: 1 });
  saver.restore(copy, note);
  expect(shows()?.text).toBe("Restored text that was not saved before the app closed.");
  expect(actions()).toEqual(["keep_restored", "use_saved"]);
  await wait(15000);
  expect(await read("a.md")).toBe("one\n");
  await saver.useTheirs("a.md", put);
  expect(await kept()).toEqual([]);

  saver.restore(copy, note);
  await saver.keepMine("a.md");
  expect(await read("a.md")).toBe("restored\n");

  // The file changed since the copy was kept: that is a conflict, not a restore.
  fake.write("b.md", "newer\n");
  const b = await open("b.md");
  saver.restore({ path: "b.md", text: "old edit\n", baseVersion: "older" }, b);
  expect(actions("b.md")).toContain("use_theirs");
  await wait(15000);
  expect(await read("b.md")).toBe("newer\n");
});

it("their_copy_is_named", async () => {
  const { saver, fake, shows, actions } = await setup();
  fake.fail("save_note", { kind: "conflict", version: "after", theirCopy: "a (their copy).md" });
  saver.edited("a.md", "mine\n");
  await saver.save("a.md");
  expect(shows()?.text).toBe("Another program saved at the same moment. Its version is kept as “a (their copy)”.");
  expect(actions()).toEqual(["dismiss"]);
});

it("failed_save_on_hidden_tab_is_marked", async () => {
  const { saver, fake } = await setup();
  fake.fail("save_note", { kind: "disk_full" });
  saver.edited("b.md", "buzz\n");
  // Leaving the tab saves it; the person is looking at a.md when this fails.
  await saver.save("b.md");
  expect([...saver.failed()]).toEqual(["b.md"]);
  expect(saver.problem("a.md")).toBeUndefined();
});

it("their_version_says_where_your_text_is", () => {
  expect(theirsBar("a")).toEqual({
    text: "This is the version on disk, read only. Your text is on the “a” tab.",
    actions: ["back"],
  });
});

it("offers no copy for a single file, which has no folder to hold one", () => {
  const shown = withoutCopies(bar({ kind: "changed" })!);
  expect(shown.actions).toEqual(["view_theirs", "use_theirs", "keep_mine"]);
  // Each hint line stays with its action.
  expect(shown.hint).toEqual([
    "View theirs opens their version, read only.",
    "Use theirs replaces your text; Ctrl+Z brings yours back.",
    "Keep mine replaces the file.",
  ]);
  expect(withoutCopies(bar({ kind: "failed", error: { kind: "other", message: "no" } })!).actions).toEqual(["retry", "copy_all"]);
});
