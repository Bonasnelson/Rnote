// The times and curves of DESIGN.md, for movement that starts from code.
import { cubicOut } from "svelte/easing";
import { flushSync } from "svelte";

export const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
/** A time in ms, or none when Windows has animation effects off. */
export const time = (ms: number) => (still() ? 0 : ms);
export const fast = 120;
export const base = 200;
export const slow = 320;
export const out = "cubic-bezier(0.16, 1, 0.3, 1)";

/** A Svelte transition: grows into place, and shrinks away. Not with `transform`: that holds a leaving item where it was. */
export const pop = (_: Element, { delay = 0, from = 0.85 } = {}) => ({
  delay: time(delay),
  duration: time(base),
  easing: cubicOut,
  css: (t: number) => `opacity: ${t}; scale: ${from + (1 - from) * t}`,
});

/** Asks the threads behind the panels to move for a moment. */
export const ripple = () => window.dispatchEvent(new Event("ripple"));

/** Runs a change of theme, which spreads out from (x, y). */
export function spread(change: () => void, x: number, y: number) {
  if (still() || !document.startViewTransition) return change();
  void document
    .startViewTransition(() => flushSync(change))
    .ready.then(() => {
      const reach = Math.hypot(Math.max(x, innerWidth - x), Math.max(y, innerHeight - y));
      document.documentElement.animate(
        { clipPath: [`circle(0 at ${x}px ${y}px)`, `circle(${reach}px at ${x}px ${y}px)`] },
        { duration: 480, easing: out, pseudoElement: "::view-transition-new(root)" },
      );
    })
    .catch(() => {});
}
