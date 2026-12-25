// Predefined structures: a few built in, and the notes kept in `Templates/`.
import type { CompletionContext, CompletionResult } from "@codemirror/autocomplete";
import { Text, type EditorState, type TransactionSpec } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { frontMatterEnd } from "../editor/decorate";
import { today } from "../views/logic";
import { notePath } from "./compare";
import { connected } from "./link";
import { slashAt } from "./slash";

const builtIn: Record<string, string> = {
  "Meeting notes": "# {{title}}\n\nDate: {{date}}\nPeople: {{cursor}}\n\n## Agenda\n\n- \n\n## Decisions\n\n- \n\n## Actions\n\n- [ ] \n",
  "Research paper":
    "# {{title}}\n\n## Abstract\n\n{{cursor}}\n\n## Introduction\n\n## Method\n\n## Results\n\n## Discussion\n\n## References\n",
  "Project plan": "# {{title}}\n\nStarted: {{date}}\n\n## Goal\n\n{{cursor}}\n\n## Milestones\n\n| Milestone | Due | Done |\n| --- | --- | --- |\n|  |  |  |\n\n## Risks\n\n- \n",
  "Weekly review": "# Week of {{date}}\n\n## Done\n\n- {{cursor}}\n\n## Waiting\n\n- \n\n## Next\n\n- [ ] \n",
};

const frontOf = (text: string) => frontMatterEnd(Text.of(text.split("\n")));

/** The change that puts `template` at the caret, on lines of its own. */
export function placed(state: EditorState, template: string, title: string, date: string): TransactionSpec {
  const { doc } = state;
  const front = frontMatterEnd(doc);
  let at = state.selection.main.head;
  let lead = "";
  // Above a note's front matter nothing may go.
  if (front >= 0 && at <= front) {
    const closing = doc.lineAt(front);
    at = Math.min(closing.to + 1, doc.length);
    if (closing.to === doc.length) lead = "\n";
  }

  let text = template.replace(/\r\n/g, "\n").replaceAll("{{title}}", () => title).replaceAll("{{date}}", () => date);
  // Its own front matter is only front matter at the very top.
  const own = frontOf(text);
  if (own >= 0 && (at > 0 || front >= 0)) {
    const after = text.indexOf("\n", own);
    text = after < 0 ? "" : text.slice(after + 1);
  }
  if (!text.endsWith("\n")) text += "\n";
  const marked = text.indexOf("{{cursor}}");
  text = text.replaceAll("{{cursor}}", "");

  const line = doc.lineAt(at);
  if (at > line.from) lead = "\n\n";
  else if (!lead && line.number > 1 && doc.line(line.number - 1).text.trim()) lead = "\n";
  const tail = doc.sliceString(at, line.to) ? "\n" : "";
  return {
    changes: { from: at, insert: lead + text + tail },
    selection: { anchor: at + lead.length + (marked < 0 ? text.length : marked) },
    scrollIntoView: true,
    userEvent: "input.paste",
  };
}

const nameOf = (path: string) => path.split("/").pop()!.replace(/\.md$/i, "");

function insert(view: EditorView, template: string) {
  if (view.state.readOnly) return;
  const path = view.state.facet(notePath)();
  view.dispatch(placed(view.state, template, path ? nameOf(path) : "", today()));
  view.focus();
}

/** Offered after `/`, beside the other commands. */
export async function templateSource(context: CompletionContext): Promise<CompletionResult | null> {
  const slash = slashAt(context);
  if (!slash) return null;
  const { from, typed } = slash;
  const offered = (label: string) => ` template: ${label}`.toLowerCase().includes(` ${typed}`);

  const own = await connected()
    ?.call("note_names", {})
    .then((notes) => notes.filter((note) => note.path.startsWith("Templates/")))
    .catch(() => []);
  const options = [
    ...Object.entries(builtIn).map(([label, text]) => ({ label, detail: "built in", read: async () => text })),
    ...(own ?? []).map(({ path }) => ({
      label: nameOf(path),
      detail: "your template",
      read: async () => (await connected()!.call("read_note", { path })).text,
    })),
  ]
    .filter(({ label }) => offered(label))
    .map(({ label, detail, read }) => ({
      label: `Template: ${label}`,
      detail,
      apply: (view: EditorView, _: unknown, start: number, end: number) => {
        view.dispatch({ changes: { from: start, to: end }, selection: { anchor: start } });
        const before = view.state.doc;
        // Typed or switched while it was read: leave the note alone.
        void read().then(
          (text) => view.state.doc === before && insert(view, text),
          () => {},
        );
      },
    }));
  return options.length ? { from, filter: false, options } : null;
}
