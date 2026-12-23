const steps = [0.7, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];

export function zoomed(zoom: number, how: "in" | "out" | "reset"): number {
  if (how === "reset") return 1;
  const next = steps.indexOf(zoom) + (how === "in" ? 1 : -1);
  return steps[Math.min(steps.length - 1, Math.max(0, next))]!;
}
