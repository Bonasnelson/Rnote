import type { CalendarEvent } from "../../../contract/types/CalendarEvent";
import { addDays } from "../plan/logic";
import { today } from "../views/logic";

/** A whole day is written `YYYY-MM-DD`; `new Date` would read that as midnight UTC. */
export const allDay = (value: string) => value.length === 10;
const localDay = (value: string) => (allDay(value) ? value : today(new Date(value)));

/** The first and last local days an event is on. The end itself is not part of it. */
function days({ start, end }: CalendarEvent): [string, string] {
  const first = localDay(start);
  const last = allDay(start) ? addDays(localDay(end), -1) : today(new Date(Math.max(+new Date(start), +new Date(end) - 1)));
  return [first, last > first ? last : first];
}

export type Placed = { event: CalendarEvent; day: string };

/** The events on any day of the range, each on its first day there, whole days before timed ones. */
export function eventsBetween(events: CalendarEvent[], from: string, to: string): Placed[] {
  return events
    .flatMap((event) => {
      const [first, last] = days(event);
      return first <= to && last >= from ? [{ event, day: first > from ? first : from }] : [];
    })
    .sort(
      (a, b) =>
        a.day.localeCompare(b.day) ||
        Number(allDay(b.event.start)) - Number(allDay(a.event.start)) ||
        +new Date(a.event.start) - +new Date(b.event.start),
    );
}

const oneLine = (text: string) => text.replace(/\s+/g, " ").trim();

/** Server text as Markdown that stays text: no links, images, HTML or code. */
export const plain = (text: string) => oneLine(text).replace(/[\\`[\]<>]/g, "\\$&");

export function meetingPath(event: CalendarEvent): string {
  const name = oneLine(event.title.replace(/[<>:"/\\|?*\x00-\x1f]/g, " "))
    .slice(0, 100)
    .replace(/[. ]+$/, "");
  return `Meetings/${localDay(event.start)} ${name || "Meeting"}.md`;
}

/** Single-quoted YAML: the one form that can hold any line. */
const quoted = (text: string) => `'${oneLine(text).replace(/'/g, "''")}'`;

export function meetingText(event: CalendarEvent): string {
  return [
    "---",
    "type: meeting",
    `date: ${localDay(event.start)}`,
    `attendees: ${quoted(event.attendees.join(", "))}`,
    `event: ${quoted(event.uid)}`,
    "---",
    "",
    `# ${plain(event.title) || "Meeting"}`,
    "",
    "",
  ].join("\n");
}

export const timeOf = ({ start }: CalendarEvent) =>
  allDay(start) ? "All day" : new Date(start).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });

export const dayLabel = (day: string) =>
  new Date(`${day}T00:00`).toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short" });
