// One list for everything that completes while typing.
import { autocompletion } from "@codemirror/autocomplete";
import { linkSource, type Targets } from "../editor/complete";
import { slashSource } from "./slash";
import { templateSource } from "./template";

export const completions = (targets: () => Promise<Targets>) =>
  autocompletion({
    override: [linkSource(targets), slashSource, templateSource],
    icons: false,
    optionClass: (option) => (option.type === "nomatch" ? "cm-nomatch" : ""),
  });
