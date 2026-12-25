import { describe, expect, it } from "vitest";
import type { CalendarEvent } from "../../../contract/types/CalendarEvent";
import { eventsBetween, meetingPath, meetingText } from "./logic";

const event = (title: string, start: string, end: string, more: Partial<CalendarEvent> = {}): CalendarEvent => ({
  uid: title,
  title,
  start,
  end,
  location: "",
  attendees: [],
  ...more,
});
const titles = (events: CalendarEvent[], from: string, to = from) => eventsBetween(events, from, to).map((one) => one.event.title);

describe("events of a day", () => {
  it("leaves the end day of a whole-day event out", () => {
    const events = [event("Trip", "2026-12-24", "2026-12-26")];
    expect(titles(events, "2026-12-23")).toEqual([]);
    expect(titles(events, "2026-12-24")).toEqual(["Trip"]);
    expect(titles(events, "2026-12-25")).toEqual(["Trip"]);
    expect(titles(events, "2026-12-26")).toEqual([]);
  });

  it("does not carry an event ending at midnight into the next day", () => {
    const events = [event("Late", "2026-12-24T22:00", "2026-12-25T00:00")];
    expect(titles(events, "2026-12-24")).toEqual(["Late"]);
    expect(titles(events, "2026-12-25")).toEqual([]);
  });

  it("places a UTC time on its local day", () => {
    // Noon in UTC is the same day in every zone from -11 to +11.
    expect(titles([event("Call", "2026-12-24T12:00Z", "2026-12-24T12:30Z")], "2026-12-24")).toEqual(["Call"]);
  });

  it("orders by day, whole days first, then by time", () => {
    const events = [
      event("Tomorrow", "2026-12-25T08:00", "2026-12-25T09:00"),
      event("Noon", "2026-12-24T12:00", "2026-12-24T13:00"),
      event("Holiday", "2026-12-24", "2026-12-25"),
      event("Morning", "2026-12-24T09:00", "2026-12-24T09:00"),
      event("Outside", "2026-12-31T09:00", "2026-12-31T10:00"),
    ];
    expect(titles(events, "2026-12-24", "2026-12-30")).toEqual(["Holiday", "Morning", "Noon", "Tomorrow"]);
  });

  it("shows an event that started before the range on its first day", () => {
    expect(eventsBetween([event("Trip", "2026-12-20", "2026-12-28")], "2026-12-24", "2026-12-30")[0]!.day).toBe("2026-12-24");
  });
});

describe("meeting note", () => {
  it("takes out what a file name cannot hold", () => {
    expect(meetingPath(event('Q4: plan / "next"? <draft>*|\\ .', "2026-12-24T09:00", "2026-12-24T10:00"))).toBe(
      "Meetings/2026-12-24 Q4 plan next draft.md",
    );
    expect(meetingPath(event(" ?? ", "2026-12-24", "2026-12-25"))).toBe("Meetings/2026-12-24 Meeting.md");
  });

  it("keeps each value on one line, quoted, with no live markup in the heading", () => {
    const meeting = event("Review <img> [[x]]\nnow", "2026-12-24T09:00", "2026-12-24T10:00", {
      uid: "a:1 #2",
      attendees: ["O'Neil", "Sam\nLee"],
    });
    expect(meetingText(meeting)).toBe(
      "---\ntype: meeting\ndate: 2026-12-24\nattendees: 'O''Neil, Sam Lee'\nevent: 'a:1 #2'\n---\n\n# Review \\<img\\> \\[\\[x\\]\\] now\n\n",
    );
  });
});
