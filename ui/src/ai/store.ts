// The settings of the optional AI. The key goes to the engine and is never read back.
import { writable } from "svelte/store";
import type { AiSettings } from "../../../contract/types/AiSettings";
import type { Engine } from "../engine/engine";
import { reason } from "../files/problems";

export type AiStore = ReturnType<typeof createAi>;
export type AiDraft = Pick<AiSettings, "provider" | "localModel" | "cloudModel">;

export function createAi(engine: Engine) {
  const state = writable<{ settings: AiSettings | null; error: string | null }>({ settings: null, error: null });
  async function run(call: () => Promise<AiSettings>) {
    try {
      state.set({ settings: await call(), error: null });
      return true;
    } catch (error) {
      state.update((now) => ({ ...now, error: reason(error) }));
      return false;
    }
  }
  return {
    state: { subscribe: state.subscribe },
    load: () => run(() => engine.call("ai_settings", {})),
    configure: (draft: AiDraft, typed: string, remove: boolean) =>
      run(() => engine.call("ai_configure", { ...draft, key: remove ? "" : typed.trim() || null })),
    models: () => engine.call("ai_models", {}),
  };
}
