// Shortcuts by name, so a command is written the same way in the menu and in the handler.
type Pressed = Pick<KeyboardEvent, "key" | "ctrlKey" | "shiftKey" | "altKey">;

export function chord(event: Pressed): string {
  // Never a shortcut with Alt: on many keyboards AltGr sends Ctrl+Alt.
  if (event.altKey) return "";
  const key = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [event.ctrlKey && "Ctrl", event.shiftKey && "Shift", key].filter(Boolean).join("+");
}

/** The areas F6 moves between, in order. */
export const zones = ["tabs", "list", "cards", "toolbar", "problem", "note", "margin"] as const;
export type Zone = (typeof zones)[number];

export function nextZone(present: readonly Zone[], from: string | undefined, by: 1 | -1): Zone | undefined {
  const order = zones.filter((zone) => present.includes(zone));
  const at = order.indexOf(from as Zone);
  if (at < 0) return by === 1 ? order[0] : order[order.length - 1];
  return order[(at + by + order.length) % order.length];
}
