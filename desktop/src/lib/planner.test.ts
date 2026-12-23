import { expect, test } from "vitest";
import { blocks, matches, refOf, snap, type DayEvent } from "./planner";
import type { WeekDay } from "./types";

function event(uid: string, start: string, end: string): DayEvent {
  const slot = { start, end };
  return { kind: "event", uid, title: uid, slot, color: null, birthday: false, open: 0, past: false };
}

function day(...entries: DayEvent[]): WeekDay {
  const sun = { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" as const } };
  return { date: "2026-12-19", sun, open: 0, agenda: [], entries };
}

const lanes = (d: WeekDay) => blocks(d).map((b) => [b.event.uid, b.lane, b.lanes]);

test("overlapping appointments lie side by side, the next one is wide again", () => {
  const d = day(event("a", "09:00", "11:00"), event("b", "10:00", "12:00"), event("c", "12:00", "13:00"));
  expect(lanes(d)).toEqual([
    ["a", 0, 2],
    ["b", 1, 2],
    ["c", 0, 1],
  ]);
});

test("a lane is used again within a group", () => {
  const d = day(event("a", "09:00", "12:00"), event("b", "09:00", "10:00"), event("c", "10:00", "11:00"));
  expect(lanes(d)).toEqual([
    ["a", 0, 2],
    ["b", 1, 2],
    ["c", 1, 2],
  ]);
});

test("over midnight it reaches the end of the day, a moment is still to be seen", () => {
  expect(blocks(day(event("a", "22:00", "02:00")))[0].until).toBe(1440);
  expect(blocks(day(event("a", "09:00", "09:00")))[0].until).toBe(570);
});

test("an entry that goes on is known by the day it began", () => {
  const e = { ...event("a", "00:00", "14:00"), date: "2026-12-17", own: { start: "18:00", end: "14:00" } };
  expect(refOf(e, "2026-12-19")).toMatchObject({ date: "2026-12-17", slot: { start: "18:00" } });
});

test("steps and filters", () => {
  expect(snap(607)).toBe(600);
  expect(snap(-20)).toBe(0);
  expect(snap(1500)).toBe(1425);
  const d = { ...day(), fits: { morning: true, afternoon: false, evening: true, wholeDay: false } };
  expect(matches(d, "morning", true)).toBe(true);
  expect(matches(d, "afternoon", false)).toBe(false);
  expect(matches({ ...d, date: "2026-12-18" }, null, true)).toBe(false);
});
