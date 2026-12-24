import { describe, expect, it } from "vitest";
import { copied, pictureIn } from "./picture";

const file = (type: string) => ({ type }) as File;
const clipboard = (types: string[], files: File[]) => ({ types, files });

describe("pictureIn", () => {
  it("takes a picture that comes without text, as a screenshot does", () => {
    const shot = file("image/png");
    expect(pictureIn(clipboard(["Files"], [shot]))).toBe(shot);
    expect(pictureIn(clipboard(["text/html", "Files"], [shot]))).toBe(shot);
  });

  it("leaves text paste as it is, also when a picture comes along", () => {
    expect(pictureIn(clipboard(["text/plain", "Files"], [file("image/png")]))).toBeNull();
    expect(pictureIn(clipboard(["text/plain"], []))).toBeNull();
    expect(pictureIn(clipboard(["Files"], [file("application/pdf")]))).toBeNull();
    expect(pictureIn(null)).toBeNull();
  });
});

const item = (parts: Record<string, string>) => ({
  types: Object.keys(parts),
  getType: async (type: string) => new Blob([parts[type]], { type }),
});

describe("copied", () => {
  it("answers the text, with the line ends a note has, even when a picture comes along", async () => {
    expect(await copied([item({ "image/png": "x", "text/plain": "a\r\nb" })])).toBe("a\nb");
  });

  it("answers the picture when there are no words", async () => {
    const found = await copied([item({ "text/plain": "", "image/png": "x" })]);
    expect((found as Blob).type).toBe("image/png");
  });

  it("answers null when there is neither", async () => {
    expect(await copied([item({ "text/html": "<b></b>" })])).toBeNull();
    expect(await copied([])).toBeNull();
  });
});
