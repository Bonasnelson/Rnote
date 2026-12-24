import { beforeEach, expect, it, vi } from "vitest";
import { pop } from "../theme/motion";
import { glide } from "./glide";

const card = {} as Element;
const box = (top: number) => ({ left: 0, top, bottom: top + 96 }) as DOMRect;

beforeEach(() => {
  vi.stubGlobal("innerHeight", 800);
  vi.stubGlobal("matchMedia", () => ({ matches: false }));
  return () => vi.unstubAllGlobals();
});

it("a_card_moves_at_once_while_the_person_types", () => {
  const places = { from: box(300), to: box(0) };
  expect(glide(card, places).duration).toBe(320);
  expect(glide(card, places, { on: false }).duration).toBe(0);
});

it("a_leaving_item_stays_where_it_is_held", () => {
  // Svelte holds it there with `transform`.
  expect(pop(card).css(0.5)).not.toContain("transform");
});
