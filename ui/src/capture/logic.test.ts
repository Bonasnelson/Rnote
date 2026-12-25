import { describe, expect, it } from "vitest";
import { byKind, clock, embeds, mediaProblem } from "./logic";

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
