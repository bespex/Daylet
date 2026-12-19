// The browser preview's answers: the click dummy's Wednesday, 16 December 2026, as the core
// computes it (src-tauri/src/view.rs, Data::example). Only today is filled; other days show their
// sun line and *Voraus*. Ticks, resolutions, suggestions and type edits change the snapshot until
// the page reloads.

import type { Calendars, Connection, Day, DayChoice, EventType, Problem, SheetEntry, TypeEdit, Types } from "./types";

const TODAY = "2026-12-16";
const WORK = "#3f51b5";
const HOME = "#2e8b57";

function ev(
  uid: string,
  title: string,
  start: string | null,
  end: string | null,
  more: { color?: string; open?: number; past?: boolean } = {},
): SheetEntry {
  return {
    kind: "event",
    uid,
    title,
    slot: start && end ? { start, end } : null,
    color: more.color ?? HOME,
    birthday: false,
    open: more.open ?? 0,
    past: more.past ?? false,
  };
}

const snapshot: Day = {
  source: "example",
  date: TODAY,
  today: TODAY,
  weekNumber: 51,
  week: [
    {
      date: "2026-12-14",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 0,
      agenda: [],
      entries: [],
    },
    {
      date: "2026-12-15",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 0,
      agenda: [],
      entries: [],
    },
    {
      date: "2026-12-16",
      sun: {
        frameStart: 420,
        frameEnd: 1320,
        busy: [
          [600, 660],
          [870, 930],
        ],
        freePercent: 86,
        phrase: { kind: "freeFrom", from: "15:30", part: "afternoon" },
      },
      open: 3,
      agenda: ["10:00 Projekt-Sync", "14:30 Zahnarzt"],
      entries: [
        ev("sync", "Projekt-Sync", "10:00", "11:00", { color: WORK, past: true }),
        { kind: "now", time: "12:00" },
        { kind: "free", from: "12:00", until: "14:30" },
        ev("dentist", "Zahnarzt", "14:30", "15:30", { open: 1 }),
        { kind: "free", from: "15:30", until: "22:00" },
      ],
    },
    {
      date: "2026-12-17",
      sun: { frameStart: 420, frameEnd: 1320, busy: [[960, 990]], freePercent: 96, phrase: { kind: "mostlyFree" } },
      open: 1,
      agenda: ["Müllabfuhr (Restmüll)", "16:00 Kurzes Telefonat"],
      entries: [
        ev("trash", "Müllabfuhr (Restmüll)", null, null, { open: 1 }),
        { kind: "free", from: "07:00", until: "16:00" },
        ev("call", "Kurzes Telefonat", "16:00", "16:30", { color: WORK }),
        { kind: "free", from: "16:30", until: "22:00" },
      ],
    },
    {
      date: "2026-12-18",
      sun: {
        frameStart: 420,
        frameEnd: 1320,
        busy: [[510, 1110]],
        freePercent: 33,
        phrase: { kind: "freeFrom", from: "18:30", part: "evening" },
      },
      open: 1,
      agenda: ["08:30 Kurzreise nach Hamburg"],
      entries: [
        { kind: "free", from: "07:00", until: "08:30" },
        ev("trip", "Kurzreise nach Hamburg", "08:30", "18:30", { open: 2 }),
        { kind: "free", from: "18:30", until: "22:00" },
      ],
    },
    {
      date: "2026-12-19",
      sun: {
        frameStart: 420,
        frameEnd: 1320,
        busy: [[1080, 1320]],
        freePercent: 73,
        phrase: { kind: "freeUntil", until: "18:00", part: "morning" },
      },
      open: 1,
      agenda: ["18:00 Leas Geburtstag"],
      entries: [
        { kind: "free", from: "07:00", until: "18:00" },
        ev("dinner", "Leas Geburtstag", "18:00", "23:00", { open: 1 }),
      ],
    },
    {
      date: "2026-12-20",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 1,
      agenda: [],
      entries: [{ kind: "free", from: "07:00", until: "22:00" }],
    },
  ],
  agenda: [
    { uid: "sync", calendar: "work", title: "Projekt-Sync", slot: { start: "10:00", end: "11:00" }, past: true },
    {
      uid: "dentist",
      calendar: "home",
      title: "Zahnarzt",
      slot: { start: "14:30", end: "15:30" },
      place: "Praxis Dr. Berg, Marktplatz 1",
      past: false,
    },
  ],
  due: [
    {
      id: "p1",
      uid: "dentist",
      title: "Versichertenkarte & Befund einstecken",
      done: false,
      event: "Zahnarzt",
      eventDate: TODAY,
      intended: false,
    },
    {
      id: "p2",
      uid: "trash",
      title: "Tonne an die Straße stellen",
      done: false,
      event: "Müllabfuhr (Restmüll)",
      eventDate: "2026-12-17",
      intended: false,
    },
    {
      id: "p3",
      uid: "trip",
      title: "Bahnticket herunterladen",
      done: false,
      event: "Kurzreise nach Hamburg",
      eventDate: "2026-12-18",
      intended: true,
    },
  ],
  ahead: [
    {
      uid: "trash",
      learn: false,
      title: "Müllabfuhr (Restmüll)",
      date: "2026-12-17",
      slot: null,
      open: 1,
      preparations: [{ id: "p2", title: "Tonne an die Straße stellen", done: false, hint: { kind: "dueOnDay" } }],
    },
    {
      uid: "trip",
      learn: false,
      title: "Kurzreise nach Hamburg",
      date: "2026-12-18",
      slot: { start: "08:30", end: "18:30" },
      open: 2,
      preparations: [
        { id: "p3", title: "Bahnticket herunterladen", done: false, hint: { kind: "intended", date: TODAY } },
        { id: "p4", title: "Koffer packen", done: false, hint: { kind: "lead", lead: "dayBefore" } },
      ],
    },
    {
      uid: "dinner",
      learn: true,
      title: "Jahresabschluss-Essen",
      date: "2026-12-21",
      slot: { start: "19:00", end: "22:00" },
      open: 1,
      preparations: [
        { id: "p5", title: "Wichtelgeschenk einpacken", done: false, hint: { kind: "lead", lead: "threeDays" } },
        { id: "p6", title: "Tischreservierung bestätigen", done: true, hint: { kind: "none" } },
      ],
    },
    {
      uid: "nye",
      learn: true,
      title: "Silvester mit Freunden",
      date: "2026-12-31",
      slot: { start: "19:30", end: "23:30" },
      open: 1,
      preparations: [
        { id: "p7", title: "Raclette-Zutaten besorgen", done: false, hint: { kind: "lead", lead: "dayBefore" } },
      ],
    },
  ],
  open: 3,
  suggestion: {
    uid: "lea",
    date: "2026-12-19",
    title: "Leas Geburtstag",
    typeName: "Geburtstag",
    reason: { kind: "contacts" },
    preparations: [
      { title: "Geschenk besorgen", lead: "oneWeek" },
      { title: "Glückwunsch vorbereiten", lead: "sameDay" },
    ],
  },
  sun: {
    frameStart: 420,
    frameEnd: 1320,
    busy: [
      [600, 660],
      [870, 930],
    ],
    freePercent: 86,
    phrase: { kind: "freeFrom", from: "15:30", part: "afternoon" },
  },
};

function recount(): void {
  snapshot.open = snapshot.due.filter((p) => !p.done).length;
  for (const g of snapshot.ahead) g.open = g.preparations.filter((p) => !p.done).length;
  const today = snapshot.week.find((d) => d.date === TODAY);
  if (today) today.open = snapshot.open;
}

/** From which day each event casts its shadow (the core: the earliest lead that has begun). */
const SHADOW_FROM: Record<string, string> = {
  trash: TODAY,
  trip: TODAY,
  dinner: "2026-12-18",
  nye: "2026-12-30",
};

const FREE: Day["sun"] = {
  frameStart: 420,
  frameEnd: 1320,
  busy: [],
  freePercent: 100,
  phrase: { kind: "wholeDay" },
};

/** ISO week number of a date. */
function weekNumber(date: string): number {
  const [y, m, d] = date.split("-").map(Number);
  const t = new Date(Date.UTC(y, m - 1, d));
  const wd = t.getUTCDay() || 7;
  t.setUTCDate(t.getUTCDate() + 4 - wd);
  const first = new Date(Date.UTC(t.getUTCFullYear(), 0, 1));
  return Math.ceil(((t.getTime() - first.getTime()) / 86_400_000 + 1) / 7);
}

/** The week around a date outside the snapshot's: free days. */
function otherWeek(date: string): Day["week"] {
  const [y, m, d] = date.split("-").map(Number);
  const t = new Date(y, m - 1, d);
  const monday = new Date(y, m - 1, d - ((t.getDay() + 6) % 7));
  return Array.from({ length: 7 }, (_, i) => {
    const x = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
    const iso = `${x.getFullYear()}-${String(x.getMonth() + 1).padStart(2, "0")}-${String(x.getDate()).padStart(2, "0")}`;
    return {
      date: iso,
      sun: structuredClone(FREE),
      open: 0,
      agenda: [],
      entries: [{ kind: "free", from: "07:00", until: "22:00" }] as SheetEntry[],
    };
  });
}

/** The days of a month with their free time, as the core's `month`. */
export function month(date: string): DayChoice[] {
  const [y, m] = date.split("-").map(Number);
  const days = new Date(y, m, 0).getDate();
  return Array.from({ length: days }, (_, i) => {
    const iso = `${y}-${String(m).padStart(2, "0")}-${String(i + 1).padStart(2, "0")}`;
    const known = snapshot.week.find((d) => d.date === iso);
    return { date: iso, freePercent: known ? known.sun.freePercent : 100 };
  });
}

export function day(date?: string): Day {
  const copy: Day = structuredClone(snapshot);
  const seen = date ?? TODAY;
  if (!copy.week.some((d) => d.date === seen)) {
    copy.week = otherWeek(seen);
    copy.weekNumber = weekNumber(seen);
  }
  copy.ahead = copy.ahead.filter((g) => (SHADOW_FROM[g.uid] ?? TODAY) <= seen);
  if (!date || date === TODAY) return copy;
  const entry = copy.week.find((d) => d.date === date);
  if (entry) {
    copy.sun = structuredClone(entry.sun);
    copy.open = 0;
  }
  copy.date = date;
  copy.agenda = [];
  copy.due = [];
  copy.open = 0;
  copy.ahead = copy.ahead.filter((g) => g.date > date);
  if (!entry) copy.sun = { ...copy.sun, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } };
  return copy;
}

export function toggle(id: string): void {
  for (const p of [...snapshot.due, ...snapshot.ahead.flatMap((g) => g.preparations)]) {
    if (p.id === id) p.done = !p.done;
  }
  recount();
}

export function intend(id: string, date: string | null): void {
  for (const g of snapshot.ahead) {
    const p = g.preparations.find((x) => x.id === id);
    if (!p) continue;
    p.hint = date ? { kind: "intended", date } : { kind: "none" };
    const listed = snapshot.due.some((d) => d.id === id);
    if (date === TODAY && !listed) {
      snapshot.due.push({ id, title: p.title, done: p.done, event: g.title, eventDate: g.date, intended: true });
    } else if (date !== TODAY && listed && g.date !== TODAY) {
      snapshot.due = snapshot.due.filter((d) => d.id !== id);
    }
  }
  recount();
}

const types_: Types = {
  own: [
    {
      id: "t-bday",
      name: "Geburtstag",
      cues: ["Kontakte", "Geburtstag"],
      preparations: [
        { title: "Geschenk besorgen", lead: "oneWeek" },
        { title: "Glückwunsch vorbereiten", lead: "sameDay" },
      ],
    },
    {
      id: "t-doc",
      name: "Arzttermin",
      cues: ["Arzt", "Vorsorge"],
      preparations: [{ title: "Versichertenkarte & Unterlagen einstecken", lead: "sameDay" }],
    },
    {
      id: "t-trash",
      name: "Müllabfuhr",
      cues: ["Müll", "Tonne"],
      preparations: [{ title: "Tonne an die Straße stellen", lead: "dayBefore" }],
    },
    {
      id: "t-trip",
      name: "Reise",
      cues: ["Reise", "Fahrt", "Flug"],
      preparations: [
        { title: "Tickets prüfen", lead: "threeDays" },
        { title: "Koffer packen", lead: "dayBefore" },
      ],
    },
  ],
  catalog: [
    {
      id: "c-visit",
      name: "Besuch",
      cues: ["Besuch", "Gäste"],
      preparations: [
        { title: "Wohnung herrichten", lead: "dayBefore" },
        { title: "Einkaufen", lead: "dayBefore" },
      ],
    },
    {
      id: "c-car",
      name: "Werkstatt / Auto",
      cues: ["Werkstatt", "TÜV", "Reifen"],
      preparations: [
        { title: "Fahrzeugschein bereitlegen", lead: "sameDay" },
        { title: "Ersatzschlüssel einpacken", lead: "sameDay" },
      ],
    },
    {
      id: "c-event",
      name: "Konzert / Event",
      cues: ["Konzert", "Theater", "Kino"],
      preparations: [
        { title: "Tickets bereithalten", lead: "sameDay" },
        { title: "Anfahrt prüfen", lead: "dayBefore" },
      ],
    },
  ],
};

let hiddenSuggestion: Day["suggestion"] = null;
let nextId = 100;

export function accept(uid: string, chosen: number[]): void {
  const s = snapshot.suggestion;
  if (!s || s.uid !== uid || chosen.length === 0) return;
  const hints = { oneWeek: "possible", sameDay: "none" } as const;
  snapshot.ahead.push({
    uid: s.uid,
    learn: false,
    title: s.title,
    date: s.date,
    slot: { start: "18:00", end: "22:00" },
    open: 0,
    preparations: chosen.map((i) => ({
      id: `${uid}-${i}`,
      title: s.preparations[i].title,
      done: false,
      hint: {
        kind: hints[s.preparations[i].lead as keyof typeof hints] ?? "none",
      } as Day["ahead"][0]["preparations"][0]["hint"],
    })),
  });
  snapshot.ahead.sort((a, b) => a.date.localeCompare(b.date));
  snapshot.suggestion = null;
  recount();
}

export function dismiss(dismissed: boolean): void {
  if (dismissed) {
    hiddenSuggestion = snapshot.suggestion;
    snapshot.suggestion = null;
  } else {
    snapshot.suggestion = hiddenSuggestion;
    hiddenSuggestion = null;
  }
}

export function add(uid: string, title: string): void {
  const g = snapshot.ahead.find((x) => x.uid === uid);
  if (!g || !title.trim()) return;
  g.preparations.push({ id: `n-${nextId++}`, title: title.trim(), done: false, hint: { kind: "none" } });
  recount();
}

export function learn(uid: string): void {
  const g = snapshot.ahead.find((x) => x.uid === uid);
  if (!g) return;
  g.learn = false;
  types_.own.push({
    id: `t-${nextId++}`,
    name: g.title,
    cues: [g.title],
    preparations: g.preparations.map((p) => ({ title: p.title, lead: "sameDay" })),
  });
}

export function types(): Types {
  return structuredClone(types_);
}

const LEADS = ["sameDay", "dayBefore", "threeDays", "oneWeek"] as const;

export function editType(edit: TypeEdit): void {
  if (edit.kind === "copy") {
    const i = types_.catalog.findIndex((t) => t.id === edit.id);
    if (i >= 0) types_.own.push({ ...types_.catalog.splice(i, 1)[0], id: `t-${nextId++}` });
    return;
  }
  const t: EventType | undefined = types_.own.find((x) => x.id === edit.id);
  if (!t) return;
  if (edit.kind === "cycleLead") {
    const p = t.preparations[edit.index];
    if (p) p.lead = LEADS[(LEADS.indexOf(p.lead) + 1) % LEADS.length];
  } else if (edit.kind === "remove") {
    t.preparations.splice(edit.index, 1);
  } else if (edit.title.trim()) {
    t.preparations.push({ title: edit.title.trim(), lead: "sameDay" });
  }
}

const account: Connection = {
  address: null,
  user: null,
  fixed: false,
  reading: false,
  readOn: null,
  readAt: null,
  problem: null,
};
const calendars_: Calendars = {
  source: "example",
  calendars: [
    { address: "/cal/privat/", name: "Privat", color: -13726889, chosen: true },
    { address: "/cal/arbeit/", name: "Arbeit", color: -12627531, chosen: true },
  ],
  birthdays: 12,
  showBirthdays: true,
};

export function connection(): Connection {
  return structuredClone(account);
}

/** The password "falsch" is refused, anything else connects. */
export async function connect(address: string, user: string, password: string): Promise<void> {
  await new Promise((done) => setTimeout(done, 600));
  if (password === "falsch") throw { kind: "unauthorized" } satisfies Problem;
  Object.assign(account, { address, user, readOn: TODAY, readAt: "11:20" });
  calendars_.source = snapshot.source = "server";
}

export function disconnect(): void {
  Object.assign(account, { address: null, user: null, readOn: null, readAt: null });
  calendars_.source = snapshot.source = "example";
}

export function calendars(): Calendars {
  return structuredClone(calendars_);
}

export function chooseCalendar(address: string, chosen: boolean): void {
  const c = calendars_.calendars.find((x) => x.address === address);
  if (c) c.chosen = chosen;
}

export function chooseBirthdays(shown: boolean): void {
  calendars_.showBirthdays = shown;
}
