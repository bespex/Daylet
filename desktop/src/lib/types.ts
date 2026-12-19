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

/** One line of a day in the week list. */
export type SheetEntry =
  | {
      kind: "event";
      uid: string;
      title: string;
      slot: Slot;
      /** `#rrggbb` of its calendar, if known. */
      color: string | null;
      birthday: boolean;
      open: number;
      past: boolean;
    }
  | { kind: "free"; from: string; until: string }
  | { kind: "now"; time: string };

export interface Day {
  /** Where the events come from. */
  source: "example" | "phone" | "server";
  date: string;
  today: string;
  weekNumber: number;
  week: {
    date: string;
    sun: Sun;
    open: number;
    agenda: string[];
    /** The day in the week list: appointments, free stretches, today the line for now. */
    entries: SheetEntry[];
  }[];
  agenda: {
    uid?: string;
    calendar?: string | null;
    title: string;
    slot: Slot;
    place?: string;
    later?: { date: string; time: string } | null;
    past: boolean;
  }[];
  due: {
    id: string;
    uid?: string;
    title: string;
    done: boolean;
    event: string;
    eventDate: string;
    intended: boolean;
  }[];
  ahead: {
    uid: string;
    /** Ask in passing whether to remember this event as a type. */
    learn: boolean;
    title: string;
    date: string;
    slot: Slot;
    open: number;
    preparations: { id: string; title: string; done: boolean; hint: Hint }[];
  }[];
  open: number;
  sun: Sun;
  suggestion: Suggestion | null;
}

/** A day to choose in the month: how much of it is free. */
export interface DayChoice {
  date: string;
  freePercent: number;
}

export type Reason = { kind: "contacts" } | { kind: "calendar"; calendar: string } | { kind: "keyword"; word: string };

export interface TypePrep {
  title: string;
  lead: Lead;
}

export interface Suggestion {
  uid: string;
  date: string;
  title: string;
  typeName: string;
  reason: Reason;
  preparations: TypePrep[];
}

export interface EventType {
  id: string;
  name: string;
  cues: string[];
  preparations: TypePrep[];
}

export interface Types {
  own: EventType[];
  catalog: EventType[];
}

export type TypeEdit =
  | { kind: "cycleLead"; id: string; index: number }
  | { kind: "remove"; id: string; index: number }
  | { kind: "add"; id: string; title: string }
  | { kind: "copy"; id: string };

/** Why the account could not be reached or kept (src-tauri/src/account.rs). */
export type Problem =
  | { kind: "address" | "network" | "unauthorized" | "notFound" | "keyring" }
  | { kind: "server" | "storage"; detail: string };

/** The CalDAV/CardDAV account; without an address the example is shown. */
export interface Connection {
  address: string | null;
  user: string | null;
  /** Given by the environment: nothing to change here. */
  fixed: boolean;
  reading: boolean;
  /** The last successful read. */
  readOn: string | null;
  readAt: string | null;
  problem: Problem | null;
}

export interface Calendars {
  source: Day["source"];
  /** `color` is ARGB as a signed number, as Android gives it. */
  calendars: { address: string; name: string; color: number | null; chosen: boolean }[];
  birthdays: number;
  showBirthdays: boolean;
}
