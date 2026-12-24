import { describe, expect, it } from "vitest";
import { pictureIn } from "./picture";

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
