// Shortcuts by name, so a command is written the same way in the menu and in the handler.
type Pressed = Pick<KeyboardEvent, "key" | "ctrlKey" | "shiftKey" | "altKey">;

export function chord(event: Pressed): string {
  // Never a shortcut with Alt: on many keyboards AltGr sends Ctrl+Alt.
  if (event.altKey) return "";
  const key = event.key.length === 1 ? event.key.toUpperCase() : event.key;
  return [event.ctrlKey && "Ctrl", event.shiftKey && "Shift", key].filter(Boolean).join("+");
}
