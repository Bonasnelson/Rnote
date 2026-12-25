// What the page adds to the preview the engine drew: coloured code and
// working footnote links.
import { colour } from "./code";

function colourBlocks(host: HTMLElement) {
  for (const block of host.querySelectorAll<HTMLElement>('pre > code[class^="language-"]')) {
    const code = block.textContent ?? "";
    void colour(code, block.className.slice("language-".length)).then((parts) => {
      if (!parts) return;
      block.replaceChildren(
        ...parts.map(({ text, classes }) => {
          if (!classes) return text;
          const part = document.createElement("span");
          part.className = classes;
          part.textContent = text;
          return part;
        }),
      );
    });
  }
}

/** A footnote's number goes to its text. The preview itself follows no link. */
function footnoteLinks(host: HTMLElement) {
  for (const link of host.querySelectorAll<HTMLAnchorElement>(".footnote-reference a")) {
    link.addEventListener("click", () => {
      const wanted = link.getAttribute("href")?.slice(1);
      const found = [...host.querySelectorAll<HTMLElement>(".footnote-definition")].find((one) => encodeURI(one.id) === wanted || one.id === wanted);
      found?.scrollIntoView({ block: "center" });
    });
  }
}

export function enhance(host: HTMLElement) {
  colourBlocks(host);
  footnoteLinks(host);
}
