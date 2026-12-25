import { describe, expect, it } from "vitest";
import { byKind, clock, embeds, fits, inPad, mediaProblem, type Stroke, hasPicture, recordAs, pdfAddress, pdfPath } from "./logic";

describe("capture", () => {
  it("embeds each file on its own line", () => {
    expect(embeds(["attachments/a.png"])).toBe("![](attachments/a.png)");
    expect(embeds(["a.pdf", "b.mp3"])).toBe("![](a.pdf)\n![](b.mp3)");
  });

  it("imports dropped emails and attaches the rest", () => {
    expect(byKind(["C:\\a\\one.EML", "C:\\a\\two.pdf", "C:\\a\\eml.txt"])).toEqual({
      emails: ["C:\\a\\one.EML"],
      files: ["C:\\a\\two.pdf", "C:\\a\\eml.txt"],
    });
  });

  it("shows a running time", () => {
    expect([clock(0), clock(65_400), clock(3_600_000)]).toEqual(["0:00", "1:05", "60:00"]);
  });

  it("says why the camera or microphone did not start", () => {
    expect(mediaProblem({ name: "NotAllowedError" }, "camera")).toContain("not allowed to use the camera");
    expect(mediaProblem({ name: "NotFoundError" }, "microphone")).toBe("No microphone was found.");
    expect(mediaProblem(new Error("busy"), "camera")).toBe("The camera could not start. Another program may be using it.");
  });
});

describe("drawing", () => {
  it("keeps points on the pad", () => {
    expect([inPad(-3), inPad(12.345), inPad(30_000)]).toEqual([0, 12.3, 20_000]);
  });

  it("stops at what the engine takes", () => {
    const short: Stroke = [[1, 1]];
    expect(fits([], true)).toBe(true);
    expect(fits(Array<Stroke>(2000).fill(short), true)).toBe(false);
    expect(fits(Array<Stroke>(2000).fill(short), false)).toBe(true);
    expect(fits([Array(100_000).fill([1, 1]) as Stroke], false)).toBe(false);
  });
});

describe("recording and photo", () => {
  it("records MP4 where the browser can, because its WebM has no length", () => {
    expect(recordAs(() => true)).toEqual({ mimeType: "audio/mp4;codecs=mp4a.40.2" });
    expect(recordAs(() => false)).toEqual({});
  });

  it("waits for a camera picture larger than the 2 by 2 placeholder", () => {
    expect(hasPicture(0)).toBe(false);
    expect(hasPicture(2)).toBe(false);
    expect(hasPicture(640)).toBe(true);
  });
});

describe("pdf marks", () => {
  const address = "http://rnotes-file.localhost/work/a%20talk%20%231.pdf";

  it("reads the path in the folder from the file's address", () => {
    expect(pdfPath(address)).toBe("work/a talk #1.pdf");
  });

  it("builds the address of a copy beside it", () => {
    expect(pdfAddress(address, "work/a talk #1-annotated.pdf")).toBe("http://rnotes-file.localhost/work/a%20talk%20%231-annotated.pdf");
  });
});
