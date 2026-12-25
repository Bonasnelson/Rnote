// The editor has no way of its own to the engine, so the app hands it over once.
import type { Engine } from "../engine/engine";

let engine: Engine | null = null;

export function connect(to: Engine) {
  engine = to;
}

/** Null until the app has started, as in the tests. */
export const connected = () => engine;
