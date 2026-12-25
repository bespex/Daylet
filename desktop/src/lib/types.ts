// What the core hands to the webview for one day (src-tauri/src/view.rs, DayDto). Dates are
// YYYY-MM-DD, times HH:MM, sun times minutes since midnight.

export type Slot = { start: string; end: string } | null;

export type Lead = "sameDay" | "dayBefore" | "threeDays" | "oneWeek";

export type Hint =
  { kind: "none" } | { kind: "intended"; date: string } | { kind: "possible" } | { kind: "lead"; lead: Lead };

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

/** An entry the user can place: are they free, are they away (daylet_view::absence::SpanDto)? */
export interface AbsenceSpan {
  uid: string;
  /** Its first and its last day. */
  date: string;
  until: string;
  title: string;
  answered: boolean;
  free: boolean;
  away: boolean;
}

/** One line of a day in the week list. */
export type SheetEntry =
  | {
      kind: "event";
      uid: string;
      /** The day it begins; missing: this one. */
      date?: string;
      title: string;
      slot: Slot;
      /** Its times on the day it begins, if it runs over several. */
      own?: Slot;
      /** Address of its calendar; null for a birthday from the contacts. */
      calendar?: string | null;
      /** `#rrggbb` of its calendar, if known. */
      color: string | null;
      birthday: boolean;
      open: number;
      past: boolean;
      /** Its calendar rests because the user is free. */
      paused?: boolean;
    }
  | { kind: "free"; from: string; until: string }
  | { kind: "now"; time: string };

/** A part of the day with its free stretches (minutes since midnight). */
export interface PhaseFree {
  kind: PartOfDay;
  /** Nothing stands in it and nothing reaches into it. */
  calm: boolean;
  /** `before` is the index in `agenda`, null after the last appointment. */
  gaps: { before: number | null; from: number; until: number }[];
}

/** A day with its sun, its appointments and its free stretches. */
export type WeekDay = Day["week"][number];

/** A part of the day to look for: *Wann passt es?* */
export type FitKind = "morning" | "afternoon" | "evening" | "wholeDay";

/** Whole weeks at once, for the planner (daylet_view::OutlookDto). */
export interface Outlook {
  weeks: WeekDay[][];
  /** Titles that occur so often that they are nothing special. */
  routine: string[];
  /** `suggest`: where *Termin hier* lays a new appointment. */
  windows: { kind: FitKind; from: string; until: string; suggest: string }[];
}

export interface Day {
  /** Where the events come from. */
  source: "example" | "phone" | "server";
  date: string;
  today: string;
  weekNumber: number;
  week: {
    date: string;
    /** A day off; the bracket under such days begins and ends here. */
    free?: boolean;
    freeBegins?: boolean;
    freeEnds?: boolean;
    sun: Sun;
    open: number;
    agenda: string[];
    /** The day in the week list: appointments, free stretches, today the line for now. */
    entries: SheetEntry[];
    /** Which windows of the day are still free, for the outlook. */
    fits?: Record<FitKind, boolean>;
  }[];
  agenda: {
    uid?: string;
    /** The day it begins and its times there: they name the occurrence. */
    date?: string;
    own?: Slot;
    /** Its calendar rests because the user is free. */
    paused?: boolean;
    calendar?: string | null;
    title: string;
    slot: Slot;
    place?: string;
    later?: { date: string; time: string } | null;
    past: boolean;
    /** Where it stands in the zoomed-in day. */
    phase?: PartOfDay;
    chip?: Chip | null;
  }[];
  /** Morning, afternoon and evening with their free stretches. */
  phases?: PhaseFree[];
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
    /** Address of its calendar; null for a birthday from the contacts. */
    calendar?: string | null;
    /** Ask in passing whether to remember this event as a type. */
    learn: boolean;
    /** The user is away then. */
    away?: boolean;
    /** A question also brings an event here that has no preparations. */
    chip?: Chip | null;
    title: string;
    date: string;
    slot: Slot;
    open: number;
    preparations: { id: string; title: string; done: boolean; hint: Hint }[];
  }[];
  open: number;
  sun: Sun;
  /** Preparations whose event is no longer on its day; asked before all else. */
  lost?: Lost | null;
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

/** The chip on an event (daylet_view::chip::ChipDto): open it asks, settled it offers. */
export interface Chip {
  /** The event, enough to open its sheet. */
  uid: string;
  date: string;
  title: string;
  calendar: string | null;
  slot: Slot;
  open: boolean;
  /** The type it was recognised as; null if only free and away are asked. */
  typeName: string | null;
  reason: Reason | null;
  /** Free and away, if they belong to it. */
  span: AbsenceSpan | null;
  /** The type's preparations to choose from, while it asks. */
  preparations: TypePrep[];
  actions: ("during" | "resting" | "route" | "celebrate" | "follow")[];
  /** What else is on in its time, for `during`. */
  during: { uid: string; date: string; title: string; calendar: string | null; slot: Slot }[];
  place: string;
  /** The days for the same event again, for `follow`. */
  later: { step: "fourWeeks" | "threeMonths" | "sixMonths" | "oneYear"; date: string }[];
}

/** Whom one can call or write to about an event (`ReachDto`): every number and address that fits. */
export interface People {
  calls: Way[];
  mails: Way[];
}

export interface Way {
  name: string;
  /** The number or the address. */
  to: string;
}

/** What the search found (`FoundDto`). */
export interface Found {
  /** Going on or still to come, the next one first. */
  coming: Hit[];
  /** Over, the last one first. */
  past: Hit[];
  types: { id: string; name: string; preparations: string[] }[];
  /** Not all hits are listed. */
  more: boolean;
  /** The days that were searched; null for the example. */
  from: string | null;
  to: string | null;
}

export interface Hit {
  uid: string;
  date: string;
  /** The day to open: today for one that is going on. */
  show: string;
  title: string;
  calendar: string | null;
  slot: Slot | null;
  /** The last day, if it runs over several. */
  until: string | null;
  place: string;
  /** The preparation that was found. */
  preparation: string | null;
  /** A series: when it was on last. */
  last: string | null;
}

/** The answer to an open chip, all at once; `chosen` are indices into its preparations. */
export interface ChipAnswer {
  fits: boolean;
  free: boolean;
  away: boolean;
  chosen: number[];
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
  | { kind: "update"; id: string; name: string; cues: string[] }
  | { kind: "delete"; id: string }
  | { kind: "copy"; id: string };

/** An appointment next to a free stretch and the minute it ends or begins. */
export interface Beside {
  title: string;
  at: number;
}

/** A free stretch of a day (minutes since midnight), returned by `free_times`. */
export interface FreeTime {
  date: string;
  from: number;
  until: number;
  allDay: boolean;
  wholeDay: string[];
  after: Beside | null;
  before: Beside | null;
  offered: string | null;
}

export interface RoundAnswer {
  name: string;
  suits: number[];
}

/** A round of *Andere fragen*, kept locally on this device. */
export interface Round {
  id: string;
  title: string;
  offers: EventTime[];
  answers: RoundAnswer[];
  best: number[];
  over: boolean;
}

/** Why the account could not be reached or kept (src-tauri/src/account.rs). */
export type Problem =
  | { kind: "address" | "network" | "unauthorized" | "notFound" | "noLists" | "keyring" }
  | { kind: "server" | "storage"; detail: string };

/** The CalDAV/CardDAV account; without an address the example is shown. */
export interface Connection {
  address: string | null;
  user: string | null;
  /** The provider it was set up with. */
  provider: string | null;
  /** Given by the environment: nothing to change here. */
  fixed: boolean;
  reading: boolean;
  /** The events are there, the contacts still come. */
  readingContacts: boolean;
  /** The last successful read. */
  readOn: string | null;
  readAt: string | null;
  /** What is shown was read by the last run; the server has not answered yet. */
  saved: boolean;
  problem: Problem | null;
  /** Calendars and address books that did not answer at the last read: they show what they held. */
  missed: string[];
  sync: SyncStatus;
}

/** How the sync of Daylet's own data goes (preparations, types, answers, shared settings). */
export interface SyncStatus {
  /** The last one that went through. */
  on: string | null;
  at: string | null;
  problem: Problem | null;
  /** Changes that are not on the server yet. */
  waiting: number;
}

/** How Daylet opens on this machine: popover at the tray icon, or sidebar at an edge of the screen. */
export interface WindowForm {
  form: "popover" | "sidebar";
  /** auto: the half of the screen with the tray icon. */
  side: "auto" | "left" | "right";
}

/** The key that shows or hides the popover, on this machine. */
export interface ToggleKey {
  /** `Ctrl+Alt+KeyD`; empty: none. */
  keys: string;
  problem: ToggleKeyProblem | null;
  /** No global keys here: only `daylet --toggle` on a key of the desktop. */
  wayland: boolean;
}

export type ToggleKeyProblem = "invalid" | "taken" | "unsupported";

/** A calendar and contacts service of the list in `bespex/Data` (`dav-providers`). */
export interface Provider {
  id: string;
  name: string;
  /** Its first domain, for a placeholder. */
  domain: string;
  /** It wants a password made for calendar and contacts. */
  appPassword: boolean;
  /** What to do on the provider's side first. */
  note: string | null;
  appPasswordLink: string | null;
  docsLink: string | null;
  /** The login name for the typed e-mail address. */
  user: string | null;
  /** The login name is the whole e-mail address. */
  byAddress: boolean;
  tested: boolean;
}

export interface Calendars {
  source: Day["source"];
  /** `color` is ARGB as a signed number, as Android gives it. */
  calendars: { address: string; name: string; color: number | null; chosen: boolean; paused: boolean }[];
  birthdays: number;
  showBirthdays: boolean;
}

/** The time of an event being looked at or changed (daylet_view::edit::DraftDto). */
export interface EventTime {
  first: string;
  last: string;
  from: string;
  until: string;
  allDay: boolean;
  /** The length, worked out by the core. */
  minutes: number;
}

/** What can be changed of an event; `reminders` in minutes before it, empty: the general ones. */
export interface EventContent {
  title: string;
  time: EventTime;
  place: string;
  notes: string;
  reminders: number[];
}

/** One occurrence as the sheet shows it (daylet_view::ics::EventDto). */
export interface EventDetail {
  uid: string;
  calendar: string;
  content: EventContent;
  /** `daily`, `weekly`, `monthly`, `yearly`, `other`; null for a single event. */
  repeat: string | null;
  series: boolean;
  seriesTimeFree: boolean;
  singleFree: boolean;
  exception: boolean;
  writable: boolean;
  invitedBy: string | null;
  guests: number;
}

export interface EventPrep {
  id: string;
  title: string;
  done: boolean;
  lead: Lead;
}

/** A preparation on its sheet (daylet_view::preps::PreparationDto). */
export interface Preparation extends EventPrep {
  uid: string;
  date: string;
  event: string;
  calendar: string | null;
  slot: Slot;
  /** Open, and not under *Heute* anyway. */
  mayIntend: boolean;
  /** Resolved for a day: it can go back to *Voraus*. */
  mayLayBack: boolean;
}

/** Preparations whose event left `date`; the nearest day it is on now is `to`. */
export interface Lost {
  uid: string;
  date: string;
  title: string;
  preparations: string[];
  to: string;
}

/** One change of the time; what follows from it, the core works out. */
export type TimeChange =
  | { kind: "day"; date: string }
  | { kind: "shiftDay"; days: number }
  | { kind: "from"; time: string }
  | { kind: "until"; time: string }
  | { kind: "lastDay"; date: string }
  | { kind: "allDay"; on: boolean }
  | { kind: "length"; minutes: number };

/** The day an event is being placed on, without the event itself; minutes since midnight. */
export interface Room {
  start: number;
  end: number;
  taken: [number, number][];
  clashes: string[];
  week: DayChoice[];
}

/** The type that fits a title being typed. */
export interface Offer {
  name: string;
  preparations: TypePrep[];
}

/** A calendar a new event can go into. */
export interface Target {
  address: string;
  name: string;
  /** ARGB as a signed number. */
  color: number | null;
}

/** Places an event could be at, recognised from its title (daylet_view::place::PlacesDto). */
export interface PlaceOffers {
  offers: { place: string; /** Whose address; null: an event of this title was there. */ contact: string | null }[];
  /** The first one stands out; otherwise the user chooses. */
  sure: boolean;
}

/** Eve, the day itself or never, and the time (`HH:MM`). */
export interface DayRule {
  on: "eve" | "day" | "never";
  at: string;
}

/** *Einstellungen → Benachrichtigungen* (daylet_view::notify::NotifyDto). */
export interface NotifySettings {
  /** On this machine. */
  enabled: boolean;
  /** Minutes before an event with a time; null: none. */
  timed: number | null;
  allDay: DayRule;
  birthday: DayRule;
  /** In the evening, what is still open today; `at` as HH:MM. */
  open: { on: boolean; at: string };
}
