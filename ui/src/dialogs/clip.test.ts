import { expect, it } from "vitest";
import { createFake } from "../engine/fake";
import { createClip, type Clip } from "./clip";

function setup() {
  const fake = createFake({});
  const opened: string[] = [];
  const made: string[] = [];
  let now!: Clip;
  const clip = createClip(fake, (next) => (now = next), (path, waiting) => {
    made.push(path);
    if (waiting) opened.push(path);
  });
  const notes = async () => (await fake.call("list_entries", {})).map((entry) => entry.path);
  return { clip, made, opened, notes, now: () => now };
}

it("opens the clipped note for someone who waited, once for two presses", async () => {
  const { clip, opened, notes, now } = setup();
  clip.show();
  const first = clip.start(" https://example.com/page ", false);
  const second = clip.start("https://example.com/page", false);
  await Promise.all([first, second]);
  expect(await notes()).toEqual(["example.com.md"]);
  expect(opened).toEqual(["example.com.md"]);
  expect(now()).toMatchObject({ open: false, busy: false, problem: "" });
});

it("leaves the person where they are when the dialog was closed", async () => {
  const { clip, made, opened, now } = setup();
  clip.show();
  const clipping = clip.start("https://example.com", true);
  clip.hide();
  await clipping;
  expect(made).toEqual(["example.com.md"]);
  expect(opened).toEqual([]);
  expect(now()).toMatchObject({ busy: false, made: "example.com.md" });
  clip.seen();
  expect(now().made).toBeUndefined();
});

it("keeps the address and says why nothing was saved", async () => {
  const { clip, opened, notes, now } = setup();
  clip.show();
  await clip.start("ftp://example.com", false);
  expect(now()).toMatchObject({ open: true, busy: false, url: "ftp://example.com" });
  expect(now().problem).toBe("Only http and https addresses can be clipped.");
  expect(opened).toEqual([]);
  expect(await notes()).toEqual([]);
});
