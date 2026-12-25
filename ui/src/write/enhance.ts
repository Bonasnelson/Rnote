// What the page adds to the preview the engine drew: coloured code, working
// footnote and citation links, a filter over tables, diagrams and printing.
import { drawDiagrams } from "../diagrams/diagrams";
import { offerPrint } from "../diagrams/print";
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

/** A citation's number goes to its entry in the list. */
function citeLinks(host: HTMLElement) {
  for (const link of host.querySelectorAll<HTMLAnchorElement>("a.cite")) {
    link.addEventListener("click", () => {
      const wanted = link.getAttribute("href")?.slice(1);
      [...host.querySelectorAll<HTMLElement>(".references li")].find((one) => one.id === wanted)?.scrollIntoView({ block: "center" });
    });
  }
}

/** Which rows hold every word asked for. */
export function matches(rows: string[], wanted: string): boolean[] {
  const words = wanted.toLowerCase().split(/\s+/).filter(Boolean);
  return rows.map((row) => words.every((word) => row.toLowerCase().includes(word)));
}

/** Hides rows in the preview only; the note is not touched. */
function tableFilters(host: HTMLElement) {
  for (const table of host.querySelectorAll("table")) {
    const rows = [...(table.tBodies[0]?.rows ?? [])];
    if (rows.length < 3 || table.previousElementSibling?.matches(".table-filter")) continue;
    const bar = Object.assign(document.createElement("div"), { className: "table-filter" });
    const field = Object.assign(document.createElement("input"), { type: "search", placeholder: "Filter rows" });
    field.setAttribute("aria-label", "Filter rows");
    const count = document.createElement("span");
    count.setAttribute("role", "status");
    field.addEventListener("input", () => {
      const shown = matches(rows.map((row) => [...row.cells].map((cell) => cell.textContent).join(" ")), field.value);
      rows.forEach((row, i) => (row.hidden = !shown[i]));
      count.textContent = field.value.trim() ? `${shown.filter(Boolean).length} of ${rows.length} rows` : "";
    });
    bar.append(field, count);
    table.before(bar);
  }
}

export function enhance(host: HTMLElement) {
  colourBlocks(host);
  footnoteLinks(host);
  citeLinks(host);
  tableFilters(host);
  drawDiagrams(host);
  offerPrint(host);
}
