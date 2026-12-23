// What the interface may ask of the engine. The fake and the real app both fit this.
import type { Call } from "../../../contract/types/Call";
import type { Events } from "../../../contract/types/Events";
import type { Results } from "../../../contract/types/Results";

export type Command = Call["command"];
export type Args<C extends Command> = Extract<Call, { command: C }>["args"];

export interface Engine {
  /** Rejects with an `EngineError`. */
  call<C extends Command>(command: C, args: Args<C>): Promise<Results[C]>;
  /** Returns the function that stops listening. */
  on<E extends keyof Events>(event: E, handler: (payload: Events[E]) => void): () => void;
}
