// A single file the person chose outside the folder is known by its full path.
import type { EngineError } from "../../../contract/types/EngineError";
import type { Results } from "../../../contract/types/Results";
import type { Command, Engine } from "../engine/engine";

export const isFile = (path: string) => /^([a-z]:|\\\\)/i.test(path);

/** The note calls, sent to the file ones for a full path, so both are saved the same way. */
export function withFiles(engine: Engine): Engine {
  return {
    on: (event, handler) => engine.on(event, handler),
    call<C extends Command>(command: C, args: Parameters<Engine["call"]>[1]): Promise<Results[C]> {
      const sent = args as { path: string; text: string; baseVersion: string; edit: number };
      const { path } = args as { path?: string };
      const file = {
        read_note: async () => {
          const { note } = await engine.call("read_file", { path: sent.path });
          if (!note) throw { kind: "not_found" } satisfies EngineError;
          return note;
        },
        save_note: () => engine.call("save_file", sent),
        keep_unsaved: () => engine.call("keep_file_unsaved", sent),
        // With no base version the engine writes a file that is gone back, never over one.
        create_note: async () => {
          const done = await engine.call("save_file", { path: sent.path, text: sent.text, baseVersion: "", edit: 0 });
          return { path: sent.path, ...done };
        },
        save_copy: async () => {
          throw { kind: "other", message: "A copy can only be saved for a note in the folder." } satisfies EngineError;
        },
      }[command as string];
      return path !== undefined && isFile(path) && file ? (file() as Promise<Results[C]>) : engine.call(command, args as never);
    },
  };
}
