// The words and answers of each bar (docs/ux-flows.md, "Problems with a note").
import { reason } from "../files/problems";
import { title } from "../files/tree";
import type { Problem } from "../save/saver";

export const labels = {
  retry: "Retry",
  retry_copy: "Retry",
  save_copy: "Save a copy",
  copy_all: "Copy all text",
  dismiss: "Dismiss",
  keep_both: "Keep both",
  keep_mine: "Keep mine",
  use_theirs: "Use theirs",
  view_theirs: "View theirs",
  save_again: "Save again",
  close: "Close",
  keep_restored: "Keep restored",
  use_saved: "Use saved file",
  back: "Back to my version",
  folder_retry: "Try again",
  folder_choose: "Choose another",
};
export type Answer = keyof typeof labels;
/** The first action is the primary one, unless `plain`: another bar on screen has it. */
/** `hint` has one line per action. A `failure` has a red icon, any other bar a warning one. */
export type Bar = { text: string; hint?: string[]; actions: Answer[]; plain?: boolean; failure?: boolean };

export function bar(problem: Problem | undefined): Bar | undefined {
  switch (problem?.kind) {
    case "failed":
      return {
        text: `Not saved. ${reason(problem.error)} Your text is still here.`,
        actions: ["retry", "save_copy", "copy_all"],
        failure: true,
      };
    case "copy_failed":
      return {
        text: `No copy saved. ${reason(problem.error)} Your text is kept for recovery.`,
        actions: ["retry_copy", "copy_all"],
        failure: true,
      };
    case "removed":
      return {
        text: "This note was moved or deleted outside RNotes. Your text is still here.",
        actions: ["save_again", "close"],
      };
    case "changed":
      return {
        text: "Another program changed this note. You also have unsaved edits.",
        hint: [
          "Keep both saves your text as a copy.",
          "View theirs opens their version, read only.",
          "Use theirs replaces your text; Ctrl+Z brings yours back.",
          "Keep mine replaces the file.",
        ],
        actions: ["keep_both", "view_theirs", "use_theirs", "keep_mine"],
      };
    case "restored":
      return {
        text: "Restored text that was not saved before the app closed.",
        actions: ["keep_restored", "use_saved"],
      };
    case "reloaded":
      return { text: "Reloaded. Another program changed this note.", actions: ["dismiss"] };
    case "their_copy":
      return {
        text: `Another program saved at the same moment. Its version is kept as “${title(problem.copy)}”.`,
        actions: ["dismiss"],
      };
    case "read_only": {
      const why =
        problem.why === "encoding"
          ? "This file uses a text encoding RNotes cannot save."
          : "The file is marked read-only.";
      return { text: `Read only. ${why}`, actions: ["dismiss"] };
    }
  }
}

/** A single file has no folder to put a copy in. */
export function withoutCopies(shown: Bar): Bar {
  const keeps = shown.actions.map((action) => !["save_copy", "retry_copy", "keep_both"].includes(action));
  return {
    ...shown,
    actions: shown.actions.filter((_, i) => keeps[i]),
    hint: shown.hint?.filter((_, i) => keeps[i]),
  };
}

/** Shown over the read-only tab of the version on disk. */
export function theirsBar(name: string): Bar {
  return { text: `This is the version on disk, read only. Your text is on the “${name}” tab.`, actions: ["back"] };
}
