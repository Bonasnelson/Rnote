// Mermaid and PlantUML blocks, drawn as pictures: a picture runs nothing.
import { markdownLanguage } from "@codemirror/lang-markdown";
import { invoke, isTauri } from "@tauri-apps/api/core";
import type { Engine } from "../engine/engine";

export type Kind = "mermaid" | "plantuml";
type Draw = (kind: Kind, source: string) => Promise<string>;

const kinds: Record<string, Kind> = { mermaid: "mermaid", plantuml: "plantuml", puml: "plantuml" };
const names: Record<Kind, string> = { mermaid: "Mermaid diagram", plantuml: "PlantUML diagram" };
export const NO_JAR = "Choose plantuml.jar first.";
const LONGEST = 20_000;

/** Gives the drawing a width and height of its own, which a picture of it needs. */
export function sized(svg: string): string {
  return svg.replace(/^<svg\b[^>]*>/, (root) => {
    const box = /\sviewBox="\s*\S+\s+\S+\s+([\d.]+)\s+([\d.]+)\s*"/.exec(root);
    if (!box) return root;
    // The rest of the style stays: Mermaid keeps its colours and font there.
    const bare = root
      .replace(/\s(?:width|height)="[^"]*"/g, "")
      .replace(/max-width:[^;"]*;?\s*/g, "")
      .replace(/\sstyle="\s*"/g, "");
    return bare.replace(/\sviewBox=/, ` width="${box[1]}" height="${box[2]}" viewBox=`);
  });
}

export function dataUrl(svg: string): string {
  let bytes = "";
  for (const byte of new TextEncoder().encode(svg)) bytes += String.fromCharCode(byte);
  return `data:image/svg+xml;base64,${btoa(bytes)}`;
}

let drawings = 0;
async function mermaidSvg(source: string): Promise<string> {
  if (source.length > LONGEST) throw new Error("The diagram is too long to draw.");
  const { default: mermaid } = await import("mermaid");
  mermaid.initialize({
    startOnLoad: false,
    // Labels stay text and nothing in a diagram can be pressed.
    securityLevel: "strict",
    suppressErrorRendering: true,
    theme: "default",
  });
  return (await mermaid.render(`diagram-${++drawings}`, source)).svg;
}

async function plantumlSvg(source: string): Promise<string> {
  if (!isTauri()) throw new Error("PlantUML needs the desktop app.");
  return invoke<string>("plantuml_render", { source });
}

/** Kept, so that typing elsewhere in the note does not draw every diagram again. */
const made = new Map<string, Promise<string>>();

export const draw: Draw = (kind, source) => {
  const key = `${kind}\n${source}`;
  let found = made.get(key);
  if (!found) {
    found = (kind === "mermaid" ? mermaidSvg(source) : plantumlSvg(source)).then((svg) => dataUrl(sized(svg)));
    if (made.size >= 50) made.delete(made.keys().next().value!);
    made.set(key, found);
    // A failure is tried again: the jar may have been chosen since.
    found.catch(() => made.delete(key));
  }
  return found;
};

/** The note with each diagram block replaced by its picture, for export. The note itself is not changed. */
export async function withDiagrams(text: string, drawer: Draw = draw): Promise<string> {
  const found: { from: number; to: number; kind: Kind; source: string }[] = [];
  markdownLanguage.parser.parse(text).iterate({
    enter(node) {
      if (node.name !== "FencedCode") return;
      const info = node.node.getChild("CodeInfo");
      const kind = info && kinds[text.slice(info.from, info.to).trim().split(/\s+/)[0]!.toLowerCase()];
      if (!kind) return false;
      const source = node.node.getChildren("CodeText").map((part) => text.slice(part.from, part.to)).join("");
      found.push({ from: node.from, to: node.to, kind, source });
      return false;
    },
  });
  let out = text;
  // From the end, so that the places before stay true.
  for (const { from, to, kind, source } of found.reverse()) {
    try {
      out = `${out.slice(0, from)}![${names[kind]}](${await drawer(kind, source)})${out.slice(to)}`;
    } catch {
      // Exported as the code it is.
    }
  }
  return out;
}

/** The engine, with diagrams drawn into what it exports. */
export function drawing(engine: Engine): Engine {
  return {
    on: (event, handler) => engine.on(event, handler),
    call: async (command, args) => {
      if (command !== "export_html") return engine.call(command, args);
      const { text } = args as { text: string };
      return engine.call(command, { ...args, text: await withDiagrams(text) } as typeof args);
    },
  };
}

function problem(block: HTMLElement, kind: Kind, message: string) {
  if (block.nextElementSibling?.matches(".diagram-problem")) return;
  const note = document.createElement("p");
  note.className = "diagram-problem";
  note.textContent = `Can't draw the ${names[kind]}. ${message}`;
  if (message === NO_JAR) {
    const choose = Object.assign(document.createElement("button"), { type: "button", textContent: "Choose plantuml.jar" });
    choose.onclick = () =>
      void invoke<string | null>("plantuml_choose").then(
        (jar) => {
          if (!jar) return;
          note.remove();
          void place(block, kind);
        },
        (error) => (note.textContent = `Can't use that file. ${error}`),
      );
    note.append(" ", choose);
  }
  block.after(note);
}

async function place(block: HTMLElement, kind: Kind) {
  try {
    const image = Object.assign(document.createElement("img"), { alt: names[kind], src: await draw(kind, block.textContent ?? "") });
    const figure = document.createElement("figure");
    figure.className = "diagram";
    figure.append(image);
    block.replaceWith(figure);
  } catch (error) {
    // Mermaid's messages run to many lines; the first says what is wrong.
    problem(block, kind, String(error instanceof Error ? error.message : error).split("\n")[0]!);
  }
}

/** Replaces the diagram code of a preview with pictures. */
export function drawDiagrams(host: HTMLElement) {
  for (const code of host.querySelectorAll<HTMLElement>('pre > code[class^="language-"]')) {
    const kind = kinds[code.className.slice("language-".length).toLowerCase()];
    if (kind) void place(code.parentElement!, kind);
  }
}
