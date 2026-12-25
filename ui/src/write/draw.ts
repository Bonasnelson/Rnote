// The editor has no way of its own to the engine, so the app hands it this once.

let drawer: ((text: string) => Promise<string>) | null = null;

export function drawWith(draw: (text: string) => Promise<string>) {
  drawer = draw;
}

/** The HTML the engine makes of a piece of Markdown, or null if it cannot. */
export async function draw(text: string): Promise<string | null> {
  try {
    return drawer ? await drawer(text) : null;
  } catch {
    return null;
  }
}
