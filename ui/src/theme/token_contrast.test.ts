import { describe, expect, it } from "vitest";
import { icons } from "./icons";
// @ts-expect-error: no @types/node here, and a CSS import reaches Vitest empty.
import { readFileSync } from "node:fs";

const css = readFileSync(new URL("./tokens.css", import.meta.url), "utf8");

// OKLCH to relative luminance, through OKLab and linear sRGB.
function linear(oklch: string): [number, number, number] {
  const [L, C, h] = oklch.match(/[\d.]+/g)!.map(Number) as [number, number, number];
  const a = C * Math.cos((h * Math.PI) / 180);
  const b = C * Math.sin((h * Math.PI) / 180);
  const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
  const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
  const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
  const clip = (v: number) => Math.min(1, Math.max(0, v));
  return [
    clip(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    clip(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    clip(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s),
  ];
}
const weigh = ([r, g, b]: number[]) => 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
const luminance = (oklch: string) => weigh(linear(oklch));
const encode = (v: number) => (v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055);
const decode = (v: number) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
/** Luminance of `front`, this opaque, over `back`, as the browser mixes them. */
function mixed(front: string, back: string, opacity: number): number {
  const under = linear(back);
  return weigh(linear(front).map((v, i) => decode(encode(v) * opacity + encode(under[i]!) * (1 - opacity))));
}
function contrast(one: string, two: string): number {
  const [hi, lo] = [luminance(one), luminance(two)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

const tokens = new Map(
  [...css.matchAll(/--([\w-]+):\s*light-dark\((oklch\([^)]*\)),\s*(oklch\([^)]*\))\)/g)].map(
    (m) => [m[1]!, { light: m[2]!, dark: m[3]! }],
  ),
);

function pairs(fronts: string[], backs: string[], min: number) {
  for (const theme of ["light", "dark"] as const)
    for (const front of fronts)
      for (const back of backs) {
        const ratio = contrast(tokens.get(front)![theme], tokens.get(back)![theme]);
        expect.soft(ratio, `${theme}: ${front} on ${back}`).toBeGreaterThanOrEqual(min);
      }
}

describe("token_contrast", () => {
  it("converts OKLCH correctly (sRGB red on white is 4.0:1)", () => {
    expect(contrast("oklch(0.62796 0.25768 29.2339)", "oklch(1 0 0)")).toBeCloseTo(3.998, 2);
  });
  it("keeps text at 4.5:1 or more", () => {
    pairs(["text", "muted", "accent", "error", "warning"], ["surface", "panel", "wash", "glass", "canvas"], 4.5);
    pairs(["on-fill"], ["fill"], 4.5);
    pairs(["on-pill"], ["pill"], 4.5);
    pairs(["on-tag"], ["blue", "green", "orange", "red", "pink", "purple"].map((tag) => `tag-${tag}`), 4.5);
  });
  it("keeps text at 4.5:1 on a see-through panel, whatever is behind it", () => {
    const opacity = Number(css.match(/--glass-opacity: (\d+)%/)![1]) / 100;
    for (const theme of ["light", "dark"] as const)
      for (const front of ["text", "muted", "accent", "error", "warning"])
        for (const back of ["canvas", "thread-1", "thread-2", "thread-3", "thread-4"]) {
          const under = mixed(tokens.get("glass")![theme], tokens.get(back)![theme], opacity);
          const [lo, hi] = [under, luminance(tokens.get(front)![theme])].sort((x, y) => x - y) as [number, number];
          expect.soft((hi + 0.05) / (lo + 0.05), `${theme}: ${front} on glass over ${back}`).toBeGreaterThanOrEqual(4.5);
        }
  });
  it("keeps control outlines at 3:1 or more", () => {
    pairs(["edge"], ["surface", "panel", "glass"], 3);
  });
  it("keeps the window buttons, which have no panel behind them, at 3:1 over the threads", () => {
    pairs(["text"], ["canvas", "thread-1", "thread-2", "thread-3", "thread-4"], 3);
  });
});

it("ships every icon as an SVG", () => {
  for (const [name, svg] of Object.entries(icons)) expect(svg, name).toContain("<svg");
});
