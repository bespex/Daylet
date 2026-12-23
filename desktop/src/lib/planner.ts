// Layout of the planner's time axis: where an appointment stands in its column. What fits and what is
// free comes from the core.

import type { EventRef } from "./ui/DayList.svelte";
import type { FitKind, SheetEntry, WeekDay } from "./types";
import { minuteOf, weekend } from "./words";

export type DayEvent = Extract<SheetEntry, { kind: "event" }>;

/** 1, 3 or 7 days on the time axis, or the weeks with lying sun bars. */
export type Range = 1 | 3 | 7 | "w";
export const RANGES: { id: Range; label: string; name: string; key: string }[] = [
  { id: 1, label: "1", name: "Ein Tag", key: "1" },
  { id: 3, label: "3", name: "Drei Tage", key: "3" },
  { id: 7, label: "7", name: "Eine Woche", key: "7" },
  { id: "w", label: "Wochen", name: "Wochen", key: "W" },
];

export const DAY = 24 * 60;
/** Appointments are pushed along in steps of this many minutes. */
export const GRID = 15;
/** Shorter ones are drawn this long, to be read and taken hold of. */
const SMALLEST = 30;

export interface Block {
  event: DayEvent;
  from: number;
  until: number;
  /** Its lane, and how many lie side by side there. */
  lane: number;
  lanes: number;
}

/** The appointments of a day in the time axis; those that overlap lie side by side. */
export function blocks(day: WeekDay): Block[] {
  const all: Block[] = [];
  for (const e of day.entries) {
    if (e.kind !== "event" || !e.slot) continue;
    const from = minuteOf(e.slot.start);
    const end = minuteOf(e.slot.end);
    const until = Math.max(end <= from && e.slot.end !== e.slot.start ? DAY : end, from + SMALLEST);
    all.push({ event: e, from, until: Math.min(until, DAY), lane: 0, lanes: 1 });
  }
  all.sort((a, b) => a.from - b.from || b.until - a.until);
  let group: Block[] = [];
  let ends: number[] = [];
  const close = () => {
    for (const b of group) b.lanes = ends.length;
    [group, ends] = [[], []];
  };
  for (const b of all) {
    if (group.length && ends.every((e) => e <= b.from)) close();
    const lane = ends.findIndex((e) => e <= b.from);
    b.lane = lane < 0 ? ends.length : lane;
    ends[b.lane] = b.until;
    group.push(b);
  }
  close();
  return all;
}

export function eventsOf(day: WeekDay | undefined): DayEvent[] {
  return (day?.entries ?? []).filter((e) => e.kind === "event");
}

/** The occurrence an entry of `date` stands for: the day and time it begins. */
export function refOf(e: DayEvent, date: string): EventRef {
  return {
    uid: e.uid,
    date: e.date ?? date,
    title: e.title,
    calendar: e.calendar ?? null,
    slot: e.own === undefined ? e.slot : e.own,
  };
}

export function snap(minutes: number): number {
  return Math.min(Math.max(Math.round(minutes / GRID) * GRID, 0), DAY - GRID);
}

/** Whether a day is one looked for; without a filter every day is. */
export function matches(day: WeekDay, fit: FitKind | null, onlyWeekend: boolean): boolean {
  return (!fit || !!day.fits?.[fit]) && (!onlyWeekend || weekend(day.date));
}
