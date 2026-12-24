// The cards beside the sidebar: the notes of the folder shown, newest first.
import type { Entry } from "../../../contract/types/Entry";
import { names, title } from "./tree";

/** A card and the gap below it. */
export const CARD = 104;
/** The name of a group of cards and the room around it. */
export const HEADING = 32;

export type Card = { path: string; name: string; modified: number };
/** The card text read so far, with the write time it was read at. */
export type Texts = ReadonlyMap<string, { modified: number; text: string }>;

/** `folder` is "" for every note; `only`, when given, leaves no others. */
export const cards = (entries: readonly Entry[], folder: string, only?: ReadonlySet<string>): Card[] =>
  entries
    .filter((e) => e.kind === "note" && (!folder || e.path.startsWith(`${folder}/`)) && (!only || only.has(e.path)))
    .map((e) => ({ path: e.path, name: title(e.path), modified: e.modified ?? 0 }))
    .sort((a, b) => b.modified - a.modified || names.compare(a.name, b.name));

/** The cards `from` up to `to` were written in the time `name` says. */
export type Group = { name: string; from: number; to: number };

/** Newest first, as `cards` gives them. A group with no card is left out. */
export function grouped(all: readonly Card[], now = new Date()): Group[] {
  // Whole days of the calendar, so a day the clock changes on is not cut short.
  const daysAgo = (days: number) => new Date(now.getFullYear(), now.getMonth(), now.getDate() - days).getTime();
  const since: [string, number][] = [["Today", daysAgo(0)], ["Yesterday", daysAgo(1)], ["Previous 7 days", daysAgo(7)], ["Older", -Infinity]];
  let to = 0;
  return since.flatMap(([name, start]) => {
    const from = to;
    while (to < all.length && all[to]!.modified >= start) to++;
    return to > from ? [{ name, from, to }] : [];
  });
}

/** Where a card starts, below the headings of its own group and those before it. */
export const topOf = (groups: readonly Group[], index: number) =>
  index * CARD + HEADING * (1 + groups.findIndex((group) => index < group.to));

/** The folder picked, or "" (all notes) once no note is left in it: the tree no longer has it. */
export const folderShown = (entries: readonly Entry[], picked: string) =>
  entries.some((e) => e.kind === "note" && e.path.startsWith(`${picked}/`)) ? picked : "";

/** The paths among these cards whose text is missing or out of date. */
export const wanted = (shown: readonly Card[], have: Texts) =>
  shown.filter((card) => have.get(card.path)?.modified !== card.modified).map((card) => card.path);

// Made once: each costs far more than its use, and scrolling asks for many dates.
const time = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit" });
const date = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
const dateAndYear = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short", year: "numeric" });

export function when(modified: number, now = new Date()) {
  const at = new Date(modified);
  if (at.toDateString() === now.toDateString()) return time.format(at);
  return (at.getFullYear() === now.getFullYear() ? date : dateAndYear).format(at);
}

/** The card a key moves to, or opens on Enter; null if the list has no use for the key. */
export function move(count: number, index: number, key: string): number | null {
  const to: Record<string, number> = { ArrowDown: index + 1, ArrowUp: index - 1, Home: 0, End: count - 1, Enter: index };
  return count && Object.hasOwn(to, key) ? Math.max(0, Math.min(count - 1, to[key]!)) : null;
}
