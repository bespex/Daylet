// What the core hands to the webview for one day (src-tauri/src/view.rs, DayDto). Dates are
// YYYY-MM-DD, times HH:MM, sun times minutes since midnight.

export type Slot = { start: string; end: string } | null;

export type Lead = "sameDay" | "dayBefore" | "threeDays" | "oneWeek";

export type Hint =
  | { kind: "none" }
  | { kind: "intended"; date: string }
  | { kind: "dueOnDay" }
  | { kind: "possible" }
  | { kind: "lead"; lead: Lead };

export type PartOfDay = "morning" | "afternoon" | "evening";

export type Phrase =
  | { kind: "wholeDay" }
  | { kind: "mostlyFree" }
  | { kind: "freeFrom"; from: string; part: PartOfDay }
  | { kind: "freeUntil"; until: string; part: PartOfDay }
  | { kind: "freeBetween"; from: string; until: string; part: PartOfDay }
  | { kind: "busy" }
  | { kind: "dayOver" };

export interface Sun {
  frameStart: number;
  frameEnd: number;
  busy: [number, number][];
  freePercent: number;
  phrase: Phrase;
}

export interface Day {
  date: string;
  today: string;
  weekNumber: number;
  week: { date: string; sun: Sun; open: number; agenda: string[] }[];
  agenda: { title: string; slot: Slot; past: boolean }[];
  due: { id: string; title: string; done: boolean; event: string; eventDate: string; intended: boolean }[];
  ahead: {
    title: string;
    date: string;
    slot: Slot;
    open: number;
    preparations: { id: string; title: string; done: boolean; hint: Hint }[];
  }[];
  open: number;
  sun: Sun;
}
