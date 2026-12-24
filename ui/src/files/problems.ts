// Engine errors in words.
import type { EngineError } from "../../../contract/types/EngineError";
import { title } from "./tree";

export function reason(error: unknown): string {
  const e = error as EngineError;
  switch (e?.kind) {
    case "folder_unavailable":
    case "other":
      return e.message;
    case "not_found":
      return "It is no longer there.";
    case "already_exists":
      return "A note with this name already exists.";
    case "read_only":
      return "It is read-only.";
    case "disk_full":
      return "The disk is full.";
    case "outside_folder":
      return "That is outside the notes folder.";
    case "not_available_yet":
      return "Not available yet.";
    default:
      return String((error as Error)?.message ?? error);
  }
}

const cannotContain = (character: string) => `A file name cannot contain “${character}”.`;

/** Why a note could not be created at `path`. */
export function nameProblem(error: unknown, path: string): string {
  const e = error as EngineError;
  if (e?.kind === "already_exists") return `“${title(path)}” already exists.`;
  if (e?.kind !== "invalid_name") return reason(error);
  switch (e.reason.kind) {
    case "character":
      return cannotContain(e.reason.character);
    case "reserved":
      return "Windows keeps this name for itself.";
    case "trailing_dot_or_space":
      return "A file name cannot end with a dot or a space.";
    case "empty":
      return "Type a name.";
    case "too_long":
      return "This name is too long.";
  }
}

export function newNotePath(folder: string, name: string): { path: string } | { problem: string } {
  // The engine reads a slash as a folder, so a typed one is refused.
  const slash = name.match(/[\\/]/);
  if (slash) return { problem: cannotContain(slash[0]) };
  const file = /\.md$/i.test(name) ? name : `${name}.md`;
  return { path: folder ? `${folder}/${file}` : file };
}
