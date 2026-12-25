import { describe, expect, test } from "vitest";
import { dataUrl, sized, withDiagrams } from "./diagrams";

const draw = async (kind: string, source: string) => {
  if (source.includes("broken")) throw new Error("no");
  return `data:${kind}:${source.trim().replaceAll("\n", "|")}`;
};

describe("withDiagrams", () => {
  test("diagram blocks become pictures, other code and text stay", async () => {
    const note = "# A\n\n```mermaid\ngraph TD\nA-->B\n```\n\n```js\nx()\n```\n\n~~~puml\nBob -> Al\n~~~\nend\n";
    expect(await withDiagrams(note, draw)).toBe(
      "# A\n\n![Mermaid diagram](data:mermaid:graph TD|A-->B)\n\n```js\nx()\n```\n\n![PlantUML diagram](data:plantuml:Bob -> Al)\nend\n",
    );
  });

  test("a diagram in a quote is drawn without the quote marks", async () => {
    expect(await withDiagrams("> ```mermaid\n> graph TD\n> A-->B\n> ```\n", draw)).toBe("> ![Mermaid diagram](data:mermaid:graph TD|A-->B)\n");
  });

  test("one that cannot be drawn stays as written", async () => {
    const note = "```mermaid\nbroken\n```\n";
    expect(await withDiagrams(note, draw)).toBe(note);
  });
});

describe("sized", () => {
  test("a drawing gets the size of its view box, so a picture of it has one", () => {
    expect(sized('<svg id="a" width="100%" style="max-width: 9px;" viewBox="-8 -8 120.5 40"><g width="100%"/></svg>')).toBe(
      '<svg id="a" width="120.5" height="40" viewBox="-8 -8 120.5 40"><g width="100%"/></svg>',
    );
    expect(sized("<svg><g/></svg>")).toBe("<svg><g/></svg>");
  });
  test("the colours kept in its style stay, without them it draws black", () => {
    expect(sized('<svg width="100%" style="--_l:#333; max-width: 9px; --_bg:white" viewBox="0 0 2 3"></svg>')).toBe(
      '<svg style="--_l:#333; --_bg:white" width="2" height="3" viewBox="0 0 2 3"></svg>',
    );
  });
});

describe("dataUrl", () => {
  test("keeps letters outside ASCII", () => {
    const url = dataUrl("<svg>é→</svg>");
    expect(url.startsWith("data:image/svg+xml;base64,")).toBe(true);
    expect(new TextDecoder().decode(Uint8Array.from(atob(url.split(",")[1]!), (c) => c.charCodeAt(0)))).toBe("<svg>é→</svg>");
  });
});
