// How the rows and cards of a list come, go and change places.
import { expoOut } from "svelte/easing";
import { fast, slow, time } from "../theme/motion";

const seen = (box: DOMRect) => box.bottom > 0 && box.top < innerHeight;

/** A Svelte animation to a new place. What was and stays out of sight, or would fly past, is simply there. */
export function glide(_: Element, { from, to }: { from: DOMRect; to: DOMRect }, { on = true } = {}) {
  const x = from.left - to.left;
  const y = from.top - to.top;
  const short = Math.hypot(x, y) < innerHeight && (seen(from) || seen(to));
  return {
    duration: on && short ? time(slow) : 0,
    easing: expoOut,
    css: (_t: number, u: number) => `transform: translate(${x * u}px, ${y * u}px)`,
  };
}

/** A Svelte transition: moves `by` px into place, `turn` places behind the first of a wave. */
export const arrive = (_: Element, { on = true, turn = 0, by = 20 } = {}) => ({
  delay: on ? time(Math.max(0, Math.min(turn, 10)) * 28) : 0,
  duration: on ? time(slow) : 0,
  easing: expoOut,
  css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${u * by}px)`,
});

/** A Svelte transition: gone at once when `on` is false, as while scrolling. */
export const leave = (_: Element, { on = true } = {}) => ({
  duration: on ? time(fast) : 0,
  css: (t: number) => `opacity: ${t}; transform: scale(${0.96 + 0.04 * t})`,
});
