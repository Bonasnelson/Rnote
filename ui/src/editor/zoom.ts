const steps = [0.7, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2];

export function zoomed(zoom: number, how: "in" | "out" | "reset"): number {
  if (how === "reset") return 1;
  // The remembered value need not be one of the steps.
  if (how === "in") return steps.find((step) => step > zoom) ?? steps.at(-1)!;
  return steps.findLast((step) => step < zoom) ?? steps[0]!;
}
