import { describe, expect, it } from "vitest";
// @ts-expect-error: no @types/node here, and a CSS import reaches Vitest empty.
import { readFileSync } from "node:fs";

const read = (path: string): string => readFileSync(new URL(path, import.meta.url), "utf8");
const tokens = read("../theme/tokens.css");
const light = (name: string) => new RegExp(`--${name}: light-dark\\(oklch\\(([^)]*)\\)`).exec(tokens)![1]!.split(" ").map(Number) as [number, number, number];
const lab = ([L, C, h]: [number, number, number]) => [L, C * Math.cos((h * Math.PI) / 180), C * Math.sin((h * Math.PI) / 180)];

function luminance([L, a, b]: number[]) {
  const l = (L! + 0.3963377774 * a! + 0.2158037573 * b!) ** 3;
  const m = (L! - 0.1055613458 * a! - 0.0638541728 * b!) ** 3;
  const s = (L! - 0.0894841775 * a! - 1.291485548 * b!) ** 3;
  const clip = (v: number) => Math.min(1, Math.max(0, v));
  return (
    0.2126 * clip(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s) +
    0.7152 * clip(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s) +
    0.0722 * clip(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s)
  );
}

describe("the colours of code", () => {
  it("are readable on the light theme", () => {
    const mixes = [...read("./write.css").matchAll(/color-mix\(in oklab, var\(--(tag-\w+)\), light-dark\(var\(--text\), var\(--tag-\w+\)\) (\d+)%\)/g)];
    expect(mixes.length).toBe(6);
    const text = lab(light("text"));
    for (const [, tag, share] of mixes) {
      const mixed = lab(light(tag!)).map((v, i) => v * (1 - Number(share) / 100) + text[i]! * (Number(share) / 100));
      for (const ground of ["surface", "panel"]) {
        const ratio = (luminance(lab(light(ground))) + 0.05) / (luminance(mixed) + 0.05);
        expect.soft(ratio, `${tag} on ${ground}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
});
