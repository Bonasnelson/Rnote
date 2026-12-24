import { describe, expect, it } from "vitest";
import { linkTarget } from "./preview";

const link = (attributes: Record<string, string>) => ({ getAttribute: (name: string) => attributes[name] ?? null });

describe("a link in the preview", () => {
  it("leads to a note when the engine marked it as a wiki link", () => {
    expect(linkTarget(link({ href: "#", "data-target": "Plan#Next" }))).toEqual({ wiki: "Plan#Next" });
  });

  it("opens outside only for web and mail addresses", () => {
    expect(linkTarget(link({ href: "https://example.com/a" }))).toEqual({ url: "https://example.com/a" });
    expect(linkTarget(link({ href: "MAILTO:a@example.com" }))).toEqual({ url: "MAILTO:a@example.com" });
    for (const href of ["javascript:alert(1)", "file:///C:/x", "#", "../other.md", ""]) expect(linkTarget(link({ href }))).toBeNull();
  });
});
