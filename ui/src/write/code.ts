// Code blocks in their own language, and folding of code and heading sections.
import { codeFolding, foldGutter, foldKeymap, LanguageDescription, syntaxHighlighting } from "@codemirror/language";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { languages } from "@codemirror/language-data";
import { Prec, type Extension } from "@codemirror/state";
import { keymap } from "@codemirror/view";
import { classHighlighter, highlightCode } from "@lezer/highlight";

export const codeSupport: Extension = [
  // Over the editor's own, which does not know the languages of code blocks.
  Prec.high(markdown({ base: markdownLanguage, codeLanguages: (name) => described(name) })),
  syntaxHighlighting(classHighlighter),
  codeFolding(),
  foldGutter(),
  keymap.of(foldKeymap),
];

/** A language by its name, or by the extension of its files (`py`, `rs`). */
const described = (name: string) =>
  LanguageDescription.matchLanguageName(languages, name, false) ?? LanguageDescription.matchFilename(languages, `x.${name}`);

/** A longer block stays in one colour. */
const LONGEST = 50_000;

export type Part = { text: string; classes: string };

/** The parts of a code block and how each is coloured; nothing for a language that is not known. */
export async function colour(code: string, language: string): Promise<Part[] | undefined> {
  const found = code.length <= LONGEST && language && described(language);
  if (!found) return;
  const { language: read } = await found.load();
  const parts: Part[] = [];
  highlightCode(
    code,
    read.parser.parse(code),
    classHighlighter,
    (text, classes) => parts.push({ text, classes }),
    () => parts.push({ text: "\n", classes: "" }),
  );
  return parts;
}
