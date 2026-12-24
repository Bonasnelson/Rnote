import { expect, test } from "vitest";
import { drawn, flow, typing, type Flow } from "./threads";

/** Runs the movement at a steady frame rate and lists the speed of every frame until it rests. */
function play(from: Flow, frame: number, most = 20) {
  const speeds: number[] = [];
  let at = from;
  for (let time = 0; time < most && (at.speed || at.push); time += frame) {
    at = flow(at, frame);
    speeds.push(at.speed);
  }
  return { at, speeds, lasted: speeds.length * frame };
}
const pushed: Flow = { push: 1, speed: 0, clock: 0 };

test("an action moves the threads for a few seconds, then they rest completely", () => {
  const { at, lasted } = play(pushed, 1 / 60);
  expect(lasted).toBeGreaterThan(2);
  expect(lasted).toBeLessThan(5);
  expect(at.speed).toBe(0);
  expect(at.push).toBe(0);
});

test("they start and stop without a jump", () => {
  const { speeds } = play(pushed, 1 / 60);
  const jumps = speeds.map((speed, i) => Math.abs(speed - (speeds[i - 1] ?? 0)));
  expect(Math.max(...jumps)).toBeLessThan(0.1);
  expect(Math.max(...speeds)).toBeGreaterThan(0.8);
});

test("a second action while they move does not jump either", () => {
  let at = pushed;
  for (let i = 0; i < 120; i++) at = flow(at, 1 / 60);
  const next = flow({ ...at, push: 1 }, 1 / 60);
  expect(Math.abs(next.speed - at.speed)).toBeLessThan(0.1);
});

test("a slow computer moves them as far as a fast one", () => {
  const fast = play(pushed, 1 / 120).at.clock;
  const slow = play(pushed, 1 / 20).at.clock;
  expect(Math.abs(slow - fast) / fast).toBeLessThan(0.1);
});

test("a very slow computer shows fewer frames, not a longer movement", () => {
  expect(play(pushed, 0.25).lasted).toBeLessThan(5);
});

test("a long pause between frames does not throw them forward", () => {
  expect(flow({ push: 0, speed: 1, clock: 0 }, 30).clock).toBeLessThan(0.1);
});

test("they are drawn in within 0.8 s, on time even when frames are missed", () => {
  expect(drawn(0)).toBe(0);
  expect(drawn(200)).toBeGreaterThan(0.4);
  expect(drawn(200)).toBeLessThan(1);
  expect(drawn(800)).toBe(1);
  expect(drawn(5000)).toBe(1);
});

const key = (more: object) => ({ key: "a", ctrlKey: false, altKey: false, metaKey: false, writes: true, ...more });

test("writing is a key pressed in a text field, not a shortcut", () => {
  expect(typing(key({}))).toBe(true);
  expect(typing(key({ key: "Backspace" }))).toBe(true);
  expect(typing(key({ writes: false }))).toBe(false);
  expect(typing(key({ key: "s", ctrlKey: true }))).toBe(false);
  expect(typing(key({ key: "Control", ctrlKey: true }))).toBe(false);
  expect(typing(key({ key: "ArrowLeft", altKey: true }))).toBe(false);
});

test("a character typed with AltGr, which Windows reports as Ctrl+Alt, is writing", () => {
  expect(typing(key({ key: "@", ctrlKey: true, altKey: true }))).toBe(true);
});
