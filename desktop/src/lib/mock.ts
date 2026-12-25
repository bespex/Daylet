// The browser preview's answers: the click dummy's Wednesday, 16 December 2026, as the core
// computes it (src-tauri/src/view.rs, Data::example). Only today is filled; other days show their
// sun line and *Voraus*. Ticks, resolutions, answers and type edits change the snapshot until
// the page reloads.

import type {
  PartOfDay,
  AbsenceSpan,
  Chip,
  ChipAnswer,
  Calendars,
  Connection,
  Provider,
  ToggleKey,
  WindowForm,
  Day,
  DayChoice,
  EventContent,
  EventDetail,
  EventPrep,
  Lead,
  Preparation,
  EventTime,
  EventType,
  Found,
  FreeTime,
  Hit,
  NotifySettings,
  Offer,
  Outlook,
  People,
  PlaceOffers,
  Problem,
  Room,
  Round,
  SheetEntry,
  Target,
  TimeChange,
  TypeEdit,
  Types,
  WeekDay,
} from "./types";

const TODAY = "2026-12-16";
const WORK = "#3f51b5";
const HOME = "#2e8b57";

import { LEADS, PHASES, phaseAt } from "./words";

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
    calendar: more.color === WORK ? "work" : "home",
    color: more.color ?? HOME,
    birthday: false,
    open: more.open ?? 0,
    past: more.past ?? false,
  };
}

/** A holiday next week, to ask about; with a work meeting on its first day. */
const holiday: AbsenceSpan = {
  uid: "tirol",
  date: "2026-12-21",
  until: "2027-01-03",
  title: "Urlaub Tirol",
  answered: false,
  free: false,
  away: false,
};

export function absence(uid: string): AbsenceSpan | null {
  return uid === holiday.uid ? { ...holiday } : null;
}

export function answerAbsence(uid: string, answer: { free: boolean; away: boolean } | null): void {
  if (uid !== holiday.uid) return;
  Object.assign(holiday, { answered: !!answer, free: !!answer?.free, away: !!answer?.away });
}

const inHoliday = (date: string): boolean => holiday.date <= date && date <= holiday.until;

/** The holiday and the meeting on the days they are on. */
function withHoliday(d: Day): Day {
  const paused = holiday.free && !!calendars_.calendars.find((c) => c.address === "/cal/arbeit/")?.paused;
  for (const w of d.week.filter((w) => inHoliday(w.date))) {
    w.free = holiday.free;
    w.freeBegins = holiday.free && w.date === holiday.date;
    w.freeEnds = holiday.free && w.date === holiday.until;
    w.agenda = [holiday.title];
    w.entries = [ev(holiday.uid, holiday.title, null, null), ...w.entries];
    if (w.date !== holiday.date) continue;
    w.agenda.push("09:00 Jour fixe");
    w.entries.splice(1, 0, { ...ev("jour", "Jour fixe", "09:00", "10:00", { color: WORK }), paused } as SheetEntry);
    if (!paused)
      w.sun = {
        ...FREE,
        busy: [[540, 600]],
        freePercent: 93,
        phrase: { kind: "mostlyFree" },
      };
  }
  for (const g of d.ahead) g.away = holiday.away && holiday.date < g.date && inHoliday(g.date);
  if (inHoliday(d.date)) {
    const later = { date: holiday.until, time: "00:00" };
    d.agenda = [
      {
        uid: holiday.uid,
        date: holiday.date,
        own: null,
        calendar: "home",
        title: holiday.title,
        slot: null,
        later,
        past: false,
      },
    ];
    if (d.date === holiday.date) {
      const slot = { start: "09:00", end: "10:00" };
      d.agenda.push({ uid: "jour", calendar: "work", title: "Jour fixe", slot, past: false, paused });
    }
    d.sun = structuredClone(d.week.find((w) => w.date === d.date)?.sun ?? d.sun);
  }
  if (!holiday.answered && d.date >= TODAY && d.date < holiday.date)
    d.ahead.push(asked(holiday.uid, holiday.title, holiday.date, null));
  if (lea.fits === null && d.date >= TODAY && d.date < lea.date)
    d.ahead.push(asked("lea", "Leas Geburtstag", lea.date, lea.slot));
  d.ahead.sort((a, b) => a.date.localeCompare(b.date));
  for (const e of [...d.agenda, ...d.ahead]) e.chip = chip(e.uid ?? "");
  return d;
}

/** An event under *Voraus* only because Daylet has a question about it. */
function asked(uid: string, title: string, date: string, slot: Chip["slot"]): Day["ahead"][number] {
  return { uid, calendar: "home", learn: false, title, date, slot, open: 0, preparations: [] };
}

/** Lea's birthday: whether the type fits, once it was said. */
const lea = {
  date: "2026-12-19",
  slot: { start: "18:00", end: "22:00" },
  fits: null as boolean | null,
  preparations: [
    { title: "Geschenk besorgen", lead: "oneWeek" },
    { title: "Glückwunsch vorbereiten", lead: "sameDay" },
  ] as Chip["preparations"],
};

/** The chips of the example, as `daylet_core::chip` gives them. */
export function chip(uid: string): Chip | null {
  const none = {
    open: false,
    reason: null,
    span: null,
    preparations: [],
    actions: [],
    during: [],
    place: "",
    later: [],
  };
  if (uid === holiday.uid) {
    if (holiday.answered && !holiday.free && !holiday.away) return null;
    const { date, title } = holiday;
    return {
      ...none,
      ...{ uid, date, title, calendar: "home", slot: null, open: !holiday.answered, typeName: null },
      span: { ...holiday },
      actions: holiday.free ? ["during", "resting"] : ["during"],
      during: [
        { uid: "jour", date, title: "Jour fixe", calendar: "work", slot: { start: "09:00", end: "10:00" } },
        {
          uid: "dinner",
          date,
          title: "Jahresabschluss-Essen",
          calendar: "home",
          slot: { start: "19:00", end: "22:00" },
        },
      ],
    };
  }
  if (uid === "lea" && lea.fits !== false)
    return {
      ...none,
      ...{ uid, date: lea.date, title: "Leas Geburtstag", calendar: null, slot: lea.slot },
      ...{ open: lea.fits === null, typeName: "Geburtstag", reason: { kind: "contacts" } },
      preparations: lea.fits === null ? lea.preparations : [],
      actions: ["celebrate"],
    };
  if (uid === "dentist" && dentistFits)
    return {
      ...none,
      ...{ uid, date: TODAY, title: "Zahnarzt", calendar: "home", slot: { start: "14:30", end: "15:30" } },
      ...{ typeName: "Arzttermin", reason: { kind: "keyword", word: "Arzt" } },
      actions: ["route", "follow"],
      place: "Praxis Dr. Berg, Marktplatz 1",
      later: [
        { step: "fourWeeks", date: "2027-01-13" },
        { step: "threeMonths", date: "2027-03-17" },
        { step: "sixMonths", date: "2027-06-16" },
        { step: "oneYear", date: "2027-12-15" },
      ],
    };
  return null;
}

/** A small search in what the example has; the real one is `daylet_core::search`. */
export function search(typed: string): Found | null {
  const query = typed.trim().toLowerCase();
  if (query.length < 2) return null;
  const hit = (date: string, title: string, start: string | null, more: Partial<Hit> = {}): Hit => ({
    ...{ uid: title, date, show: date, title, calendar: "home", until: null, place: "", preparation: null, last: null },
    slot: start ? { start, end: start } : null,
    ...more,
  });
  const all = [
    hit(TODAY, "Zahnarzt", "14:30", { uid: "dentist", place: "Praxis Dr. Berg, Marktplatz 1" }),
    hit("2026-12-18", "Kurzreise nach Hamburg", "08:30", { uid: "trip", preparation: "Koffer packen" }),
    hit(lea.date, "Leas Geburtstag", lea.slot.start, { uid: "lea", last: "2025-12-19" }),
    hit(holiday.date, holiday.title, null, { uid: holiday.uid, until: holiday.until }),
    hit("2026-05-12", "Zahnarzt", "09:00", { place: "Praxis Dr. Berg, Marktplatz 1" }),
    hit("2025-10-02", "Zahnarzt Kontrolle", "11:00"),
  ].filter((h) => `${h.title} ${h.place} ${h.preparation ?? ""}`.toLowerCase().includes(query));
  return {
    coming: all.filter((h) => h.date >= TODAY),
    past: all.filter((h) => h.date < TODAY),
    types: types()
      .own.map((t) => ({ id: t.id, name: t.name, preparations: t.preparations.map((p) => p.title) }))
      .filter((t) => [t.name, ...t.preparations].join(" ").toLowerCase().includes(query)),
    more: false,
    from: "2024-12-16",
    to: "2027-12-16",
  };
}

export function people(uid: string): People {
  if (uid === "dentist")
    return {
      calls: [{ name: "Dr. Kai Berg", to: "0421 55 01 23" }],
      mails: [{ name: "Dr. Kai Berg", to: "praxis@example.org" }],
    };
  if (uid === "lea")
    return {
      calls: [
        { name: "Lea Brandt", to: "0170 555 01" },
        { name: "Lea Brandt", to: "0421 55 04 56" },
      ],
      mails: [],
    };
  return { calls: [], mails: [] };
}

export function writeMail(address: string): void {
  console.info("mailto:", address);
}

let dentistFits = true;
let backToBefore: (() => void) | null = null;

export function answerChip(uid: string, a: ChipAnswer): void {
  const before = [structuredClone(holiday), lea.fits, dentistFits, structuredClone(snapshot.ahead)] as const;
  backToBefore = () => {
    Object.assign(holiday, before[0]);
    [, lea.fits, dentistFits, snapshot.ahead] = before;
    recount();
  };
  if (uid === holiday.uid) answerAbsence(uid, a);
  if (uid === "dentist") dentistFits = a.fits;
  if (uid !== "lea") return;
  lea.fits = a.fits;
  if (!a.fits || !a.chosen.length) return;
  const hints = { oneWeek: "possible", sameDay: "none" } as const;
  snapshot.ahead.push({
    ...asked("lea", "Leas Geburtstag", lea.date, lea.slot),
    preparations: a.chosen.map((i) => ({
      id: `lea-${i}`,
      title: lea.preparations[i].title,
      done: false,
      hint: { kind: hints[lea.preparations[i].lead as keyof typeof hints] },
    })),
  });
  recount();
}

export function undoChip(): void {
  backToBefore?.();
  backToBefore = null;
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
      uid: "trip",
      calendar: "home",
      learn: false,
      title: "Kurzreise nach Hamburg",
      date: "2026-12-18",
      slot: { start: "08:30", end: "18:30" },
      open: 2,
      preparations: [{ id: "p4", title: "Koffer packen", done: false, hint: { kind: "lead", lead: "dayBefore" } }],
    },
    {
      uid: "dinner",
      calendar: "home",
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
      calendar: "home",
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
  // `?lost` shows the question for preparations whose event left its day
  lost: location.search.includes("lost")
    ? { uid: "yoga", date: "2026-12-16", title: "Yoga", preparations: ["Matte einpacken"], to: "2026-12-17" }
    : null,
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

/** The parts of the day and their free stretches, as the core's `Phase::free` (simplified). */
function withPhases(d: Day): Day {
  for (const a of d.agenda) {
    const start = a.slot ? minutes(a.slot.start) : null;
    a.phase = start === null ? "morning" : phaseAt(start);
  }
  d.phases = (Object.keys(PHASES) as PartOfDay[]).map((kind) => {
    const open = { morning: 480, afternoon: 720, evening: 1080 }[kind];
    const close = { morning: 720, afternoon: 1080, evening: 1380 }[kind];
    const gaps: { before: number | null; from: number; until: number }[] = [];
    let cursor = open;
    let here = false;
    d.agenda.forEach((a, i) => {
      if (a.phase !== kind) return;
      here = true;
      if (!a.slot) return;
      if (minutes(a.slot.start) >= cursor + 60) gaps.push({ before: i, from: cursor, until: minutes(a.slot.start) });
      cursor = Math.max(cursor, minutes(a.slot.end));
    });
    if (here && close >= cursor + 60) gaps.push({ before: null, from: cursor, until: close });
    return { kind, calm: !here, gaps };
  });
  return d;
}

export function day(date?: string): Day {
  return withPhases(exampleDay(date));
}

function exampleDay(date?: string): Day {
  const copy: Day = structuredClone(snapshot);
  const seen = date ?? TODAY;
  if (!copy.week.some((d) => d.date === seen)) {
    copy.week = otherWeek(seen);
    copy.weekNumber = weekNumber(seen);
  }
  copy.ahead = copy.ahead.filter((g) => (SHADOW_FROM[g.uid] ?? TODAY) <= seen);
  if (!date || date === TODAY) return withHoliday(copy);
  const entry = copy.week.find((d) => d.date === date);
  if (entry) {
    copy.sun = structuredClone(entry.sun);
    copy.open = 0;
  }
  copy.date = date;
  copy.agenda = placedOn(date).map(agendaOf);
  copy.due = [];
  copy.open = 0;
  copy.ahead = copy.ahead.filter((g) => g.date > date);
  if (!entry) copy.sun = { ...copy.sun, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } };
  return withHoliday(copy);
}

/** The events of the sheet that lie on a day, by time: those moved in the preview stand where they are now. */
function placedOn(date: string): EventDetail[] {
  const key = (d: EventDetail) => (d.content.time.allDay ? "" : d.content.time.from);
  return Object.values(details)
    .filter((d) => d.content.time.first === date)
    .sort((a, b) => key(a).localeCompare(key(b)));
}

function agendaOf(d: EventDetail): Day["agenda"][number] {
  const t = d.content.time;
  return {
    uid: d.uid,
    calendar: d.calendar,
    title: d.content.title,
    slot: t.allDay ? null : { start: t.from, end: t.until },
    place: d.content.place || undefined,
    past: t.first < TODAY || (t.first === TODAY && !t.allDay && t.until <= "12:00"),
  };
}

/** Whole weeks as the core's `outlook`: sun and windows follow the events. */
export function outlook(start: string, weeks: number): Outlook {
  const windows: Outlook["windows"] = [
    { kind: "morning", from: "07:00", until: "12:00", suggest: "09:00" },
    { kind: "afternoon", from: "12:00", until: "18:00", suggest: "14:00" },
    { kind: "evening", from: "18:00", until: "22:00", suggest: "18:30" },
    { kind: "wholeDay", from: "07:00", until: "22:00", suggest: "10:00" },
  ];
  const place = (w: WeekDay): WeekDay => {
    const others = w.entries.filter((e) => e.kind === "event" && details[e.uid]?.content.title !== e.title);
    const own = placedOn(w.date).map((d) => {
      const a = agendaOf(d);
      const color = d.calendar === "work" ? WORK : HOME;
      return {
        ...ev(d.uid, a.title, a.slot?.start ?? null, a.slot?.end ?? null, { color, past: a.past }),
        date: w.date,
      };
    });
    const events = [...others, ...own].filter((e) => e.kind === "event");
    events.sort((a, b) => (a.slot?.start ?? "").localeCompare(b.slot?.start ?? ""));
    const busy = events
      .filter((e) => e.slot && !e.paused)
      .map((e) => [minutes(e.slot!.start), minutes(e.slot!.end)] as [number, number]);
    const free = (from: string, until: string) =>
      w.date >= TODAY && !busy.some(([a, b]) => a < minutes(until) && b > minutes(from));
    const taken = busy.reduce((sum, [a, b]) => sum + b - a, 0);
    return {
      ...w,
      entries: events,
      agenda: events.map((e) => (e.slot ? `${e.slot.start} ${e.title}` : e.title)),
      sun: {
        ...FREE,
        busy,
        freePercent: Math.max(0, Math.round(100 - taken / 9)),
        phrase: { kind: busy.length ? "mostlyFree" : "wholeDay" },
      },
      fits: Object.fromEntries(windows.map((x) => [x.kind, free(x.from, x.until)])) as WeekDay["fits"],
    };
  };
  return {
    weeks: Array.from({ length: weeks }, (_, i) => day(plusDays(start, i * 7)).week.map(place)),
    routine: [],
    windows,
  };
}

export function openPlanner(date: string | null): void {
  window.open(`#planner${date ? `/${date}` : ""}`, "_blank");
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

let nextId = 100;

/** The leads chosen here; the example's own are not told apart. */
const leads: Record<string, Lead> = {};
let restore: (() => void) | null = null;

function found(id: string): Preparation | null {
  const g = snapshot.ahead.find((x) => x.preparations.some((p) => p.id === id));
  const d = snapshot.due.find((p) => p.id === id);
  const p = g?.preparations.find((x) => x.id === id) ?? d;
  if (!p) return null;
  const a = snapshot.agenda.find((x) => x.uid === d?.uid);
  const date = g?.date ?? d!.eventDate;
  const hinted = "hint" in p && p.hint.kind === "lead" ? p.hint.lead : "sameDay";
  return {
    id,
    title: p.title,
    done: p.done,
    lead: leads[id] ?? hinted,
    uid: g?.uid ?? d?.uid ?? "",
    date,
    event: g?.title ?? d!.event,
    calendar: g?.calendar ?? a?.calendar ?? null,
    slot: g?.slot ?? a?.slot ?? null,
    mayIntend: !p.done && date > TODAY && !d,
    mayLayBack: !p.done && date > TODAY && !!d?.intended,
  };
}

export function preparation(id: string): Preparation | null {
  return found(id);
}

export function changePreparation(id: string, change: { title?: string; lead?: Lead }): void {
  for (const p of [...snapshot.due, ...snapshot.ahead.flatMap((g) => g.preparations)]) {
    if (p.id !== id) continue;
    if (change.title) p.title = change.title;
    if (change.lead && "hint" in p) p.hint = { kind: "lead", lead: change.lead };
  }
  if (change.lead) leads[id] = change.lead;
}

export function removePreparation(id: string): void {
  const before = structuredClone({ due: snapshot.due, ahead: snapshot.ahead });
  restore = () => Object.assign(snapshot, before);
  snapshot.due = snapshot.due.filter((p) => p.id !== id);
  for (const g of snapshot.ahead) g.preparations = g.preparations.filter((p) => p.id !== id);
  snapshot.ahead = snapshot.ahead.filter((g) => g.preparations.length > 0);
  recount();
}

export function restorePreparations(): void {
  restore?.();
  restore = null;
  recount();
}

export function settleLost(): void {
  const lost = snapshot.lost;
  restore = () => (snapshot.lost = lost);
  snapshot.lost = null;
}

export function add(uid: string, title: string, lead: Lead): void {
  if (!title.trim()) return;
  leads[`n-${nextId}`] = lead;
  const g = snapshot.ahead.find((x) => x.uid === uid);
  const a = snapshot.agenda.find((x) => x.uid === uid);
  if (g)
    g.preparations.push({
      id: `n-${nextId++}`,
      title: title.trim(),
      done: false,
      hint: lead === "sameDay" ? { kind: "none" } : { kind: "lead", lead },
    });
  else if (a)
    snapshot.due.push({
      id: `n-${nextId++}`,
      uid,
      title: title.trim(),
      done: false,
      event: a.title,
      eventDate: TODAY,
      intended: false,
    });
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

let typeBefore: { kind: "updated"; value: EventType } | { kind: "deleted"; pos: number; value: EventType } | null =
  null;

export function editType(edit: TypeEdit): void {
  if (edit.kind === "copy") {
    const i = types_.catalog.findIndex((t) => t.id === edit.id);
    if (i >= 0) types_.own.push({ ...types_.catalog.splice(i, 1)[0], id: `t-${nextId++}` });
    return;
  }
  if (edit.kind === "delete") {
    const pos = types_.own.findIndex((x) => x.id === edit.id);
    if (pos >= 0) {
      const [removed] = types_.own.splice(pos, 1);
      typeBefore = { kind: "deleted", pos, value: structuredClone(removed) };
    }
    return;
  }
  const t: EventType | undefined = types_.own.find((x) => x.id === edit.id);
  if (!t) return;
  if (edit.kind === "cycleLead") {
    const p = t.preparations[edit.index];
    if (p) p.lead = LEADS[(LEADS.indexOf(p.lead) + 1) % LEADS.length];
  } else if (edit.kind === "remove") {
    t.preparations.splice(edit.index, 1);
  } else if (edit.kind === "update") {
    const name = edit.name.trim();
    if (!name) return;
    typeBefore = { kind: "updated", value: structuredClone(t) };
    t.name = name;
    t.cues = edit.cues.map((c) => c.trim()).filter(Boolean);
  } else if (edit.title.trim()) {
    t.preparations.push({ title: edit.title.trim(), lead: "sameDay" });
  }
}

export function undoType(): void {
  const b = typeBefore;
  typeBefore = null;
  if (!b) return;
  if (b.kind === "deleted") {
    types_.own.splice(Math.min(b.pos, types_.own.length), 0, b.value);
  } else {
    const i = types_.own.findIndex((x) => x.id === b.value.id);
    if (i >= 0) types_.own[i] = b.value;
    else types_.own.push(b.value);
  }
}

const mockRounds: Round[] = [];

export function freeTimes(start: string, days: number, window: string, length: number): FreeTime[] {
  const [from, until] =
    window === "morning"
      ? [480, 720]
      : window === "afternoon"
        ? [720, 1080]
        : window === "evening"
          ? [1080, 1320]
          : [480, 1320];
  if (until - from < length) return [];
  const out: FreeTime[] = [];
  const base = new Date(`${start}T12:00:00`);
  for (let i = 0; i < Math.min(days, 14); i += 2) {
    const d = new Date(base.getTime() + i * 86_400_000);
    const date = d.toISOString().slice(0, 10);
    out.push({
      date,
      from,
      until,
      allDay: window === "wholeDay",
      wholeDay: [],
      after: null,
      before: null,
      offered: mockRounds.find((r) => r.offers.some((o) => o.first === date))?.title ?? null,
    });
  }
  return out;
}

export function rounds(): Round[] {
  return structuredClone(mockRounds);
}

export function putRound(round: Round): Round {
  const copy = structuredClone(round);
  if (!copy.id) copy.id = `r-${nextId++}`;
  const i = mockRounds.findIndex((r) => r.id === copy.id);
  if (i >= 0) mockRounds[i] = copy;
  else mockRounds.push(copy);
  return structuredClone(copy);
}

export function answerRound(id: string, name: string, suits: number[]): void {
  const r = mockRounds.find((x) => x.id === id);
  if (!r) return;
  const trimmed = name.trim();
  const i = r.answers.findIndex((a) => a.name.toLowerCase() === trimmed.toLowerCase());
  if (i >= 0) r.answers[i].suits = [...suits];
  else r.answers.push({ name: trimmed, suits: [...suits] });
}

export function endRound(id: string): void {
  const i = mockRounds.findIndex((x) => x.id === id);
  if (i >= 0) mockRounds.splice(i, 1);
}

const account: Connection = {
  address: null,
  user: null,
  provider: null,
  fixed: false,
  reading: false,
  readingContacts: false,
  missed: [],
  readOn: null,
  readAt: null,
  saved: false,
  problem: null,
  sync: { on: null, at: null, problem: null, waiting: 0 },
};
const calendars_: Calendars = {
  source: "example",
  calendars: [
    { address: "/cal/privat/", name: "Privat", color: -13726889, chosen: true, paused: false },
    { address: "/cal/arbeit/", name: "Arbeit", color: -12627531, chosen: true, paused: false },
  ],
  birthdays: 12,
  showBirthdays: true,
};

export function connection(): Connection {
  return structuredClone(account);
}

const providers_: Omit<Provider, "user">[] = [
  {
    id: "mailbox-org",
    name: "mailbox.org",
    domain: "mailbox.org",
    appPassword: true,
    note: "Lege in den mailbox.org-Einstellungen unter Sicherheit → Anwendungspasswörter ein Passwort für Kalender und Adressbuch (CalDAV/CardDAV) an. E-Mail-App-Passwörter gelten hier nicht.",
    appPasswordLink: "https://kb.mailbox.org/",
    docsLink: "https://kb.mailbox.org/",
    byAddress: true,
    tested: true,
  },
  {
    id: "posteo",
    name: "Posteo",
    domain: "posteo.de",
    appPassword: false,
    note: null,
    appPasswordLink: null,
    docsLink: "https://posteo.de/hilfe",
    byAddress: true,
    tested: false,
  },
  {
    id: "beispiel",
    name: "Beispiel Mail",
    domain: "beispiel.net",
    appPassword: false,
    note: null,
    appPasswordLink: null,
    docsLink: null,
    byAddress: false,
    tested: false,
  },
];

const toggleKey_: ToggleKey = { keys: "", problem: null, wayland: false };

const windowForm_: WindowForm = { form: "popover", side: "auto" };

export function windowForm(): WindowForm {
  return { ...windowForm_ };
}

export function setWindowForm(form: WindowForm): void {
  Object.assign(windowForm_, form);
}

export function toggleKey(): ToggleKey {
  return { ...toggleKey_ };
}

/** Ctrl+Alt+KeyT is taken (by the terminal), anything else is held. */
export function setToggleKey(keys: string): void {
  if (keys === "Ctrl+Alt+KeyT") throw "taken";
  Object.assign(toggleKey_, { keys, problem: null });
}

export function providers(): Provider[] {
  return providers_.map((p) => ({ ...p, user: null }));
}

export function findProvider(typed: string, id: string | null = null): Provider | null {
  const t = typed.trim().toLowerCase();
  const domain = t.includes("@") ? t.split("@").pop() : t.includes("/") || t.includes(":") ? "" : t;
  const p = id ? providers_.find((x) => x.id === id) : providers_.find((x) => x.domain === domain);
  if (!p) return null;
  const local = t.includes("@") ? typed.trim().split("@")[0] : "";
  const user = local ? (p.byAddress ? typed.trim() : local) : null;
  return { ...p, user };
}

export function openProviderLink(id: string, page: string): void {
  console.info("open", id, page);
}

/** The password "falsch" is refused, anything else connects. */
export async function connect(address: string, user: string, password: string, provider: string | null): Promise<void> {
  await new Promise((done) => setTimeout(done, 600));
  if (password === "falsch") throw { kind: "unauthorized" } satisfies Problem;
  const p = provider ? providers_.find((x) => x.id === provider) : findProvider(address);
  user = user.trim() || findProvider(address)?.user || address;
  Object.assign(account, { address, user, provider: p?.name ?? null, readOn: TODAY, readAt: "11:20" });
  calendars_.source = snapshot.source = "server";
}

export function disconnect(): void {
  Object.assign(account, { address: null, user: null, provider: null, readOn: null, readAt: null });
  calendars_.source = snapshot.source = "example";
}

export function calendars(): Calendars {
  return structuredClone(calendars_);
}

export function chooseCalendar(address: string, chosen: boolean): void {
  const c = calendars_.calendars.find((x) => x.address === address);
  if (c) c.chosen = chosen;
}

export function pauseCalendar(address: string, paused: boolean): void {
  const c = calendars_.calendars.find((x) => x.address === address);
  if (c) c.paused = paused;
}

export function chooseBirthdays(shown: boolean): void {
  calendars_.showBirthdays = shown;
}

// ---- events on the sheet --------------------------------------------------------------------------

function minutes(hhmm: string): number {
  return Number(hhmm.slice(0, 2)) * 60 + Number(hhmm.slice(3, 5));
}

function clock(m: number): string {
  const x = ((m % 1440) + 1440) % 1440;
  return `${String(Math.floor(x / 60)).padStart(2, "0")}:${String(x % 60).padStart(2, "0")}`;
}

function plusDays(date: string, days: number): string {
  const [y, m, d] = date.split("-").map(Number);
  const t = new Date(Date.UTC(y, m - 1, d + days));
  return t.toISOString().slice(0, 10);
}

function daysBetween(a: string, b: string): number {
  return Math.round((Date.parse(b) - Date.parse(a)) / 86_400_000);
}

function time(first: string, from: string | null, until: string | null, last = first): EventTime {
  const t: EventTime = { first, last, from: from ?? "09:00", until: until ?? "10:00", allDay: !from, minutes: 0 };
  t.minutes = length(t);
  return t;
}

function length(t: EventTime): number {
  return t.allDay ? 0 : daysBetween(t.first, t.last) * 1440 + minutes(t.until) - minutes(t.from);
}

function detail(
  uid: string,
  calendar: string,
  title: string,
  t: EventTime,
  more: Partial<EventDetail> & { place?: string; notes?: string } = {},
): EventDetail {
  const { place = "", notes = "", ...rest } = more;
  return {
    uid,
    calendar,
    content: { title, time: t, place, notes, reminders: [] },
    repeat: null,
    series: false,
    seriesTimeFree: false,
    singleFree: true,
    exception: false,
    writable: true,
    invitedBy: null,
    guests: 0,
    ...rest,
  };
}

const details: Record<string, EventDetail> = {
  sync: detail("sync", "work", "Projekt-Sync", time(TODAY, "10:00", "11:00"), {
    repeat: "weekly",
    series: true,
    seriesTimeFree: true,
    invitedBy: "Anna Weber",
    guests: 4,
    notes: "Raum 3.14 oder per Video.",
  }),
  dentist: detail("dentist", "home", "Zahnarzt", time(TODAY, "14:30", "15:30"), {
    place: "Praxis Dr. Berg, Marktplatz 1",
    notes: "Kontrolle und Zahnreinigung.\nBefund vom Röntgen mitbringen.",
  }),
  trash: detail("trash", "home", "Müllabfuhr (Restmüll)", time("2026-12-17", null, null), {
    repeat: "other",
    series: true,
  }),
  call: detail("call", "work", "Kurzes Telefonat", time("2026-12-17", "16:00", "16:30")),
  trip: detail("trip", "home", "Kurzreise nach Hamburg", time("2026-12-18", "08:30", "18:30"), {
    place: "Hamburg Hbf",
  }),
  dinner: detail("dinner", "home", "Jahresabschluss-Essen", time("2026-12-21", "19:00", "22:00"), {
    place: "Trattoria Da Enzo",
    guests: 6,
  }),
  nye: detail("nye", "home", "Silvester mit Freunden", time("2026-12-31", "19:30", "23:30")),
};

export function event(_calendar: string, uid: string, date: string, _start: string | null): EventDetail | null {
  const d = details[uid];
  if (!d) return null;
  const copy = structuredClone(d);
  if (copy.series && copy.content.time.first !== date) {
    const shift = daysBetween(copy.content.time.first, date);
    copy.content.time.first = date;
    copy.content.time.last = plusDays(copy.content.time.last, shift);
  }
  return copy;
}

export function eventPreparations(uid: string, date: string): EventPrep[] {
  const due = snapshot.due.filter((p) => p.uid === uid && p.eventDate === date);
  const ahead = snapshot.ahead.find((g) => g.uid === uid && g.date === date)?.preparations ?? [];
  const all = [...due, ...ahead].map((p) => ({ id: p.id, title: p.title, done: p.done, lead: found(p.id)!.lead }));
  return all.filter((p, i) => all.findIndex((q) => q.id === p.id) === i);
}

export function changeTime(draft: EventTime, change: TimeChange): EventTime {
  const t = { ...draft };
  const span = daysBetween(t.first, t.last);
  const keep = t.allDay ? 0 : length(t);
  switch (change.kind) {
    case "day":
      t.first = change.date;
      t.last = plusDays(change.date, span);
      break;
    case "shiftDay":
      t.first = plusDays(t.first, change.days);
      t.last = plusDays(t.last, change.days);
      break;
    case "from": {
      t.from = change.time;
      const end = minutes(change.time) + keep;
      t.last = plusDays(t.first, Math.floor(end / 1440));
      t.until = clock(end);
      break;
    }
    case "until":
      t.until = change.time;
      if (t.first === t.last && minutes(t.until) <= minutes(t.from)) t.until = clock(minutes(t.from) + 15);
      break;
    case "lastDay":
      t.last = change.date < t.first ? t.first : change.date;
      break;
    case "allDay":
      t.allDay = change.on;
      if (!change.on) t.last = t.first;
      break;
    case "length": {
      t.allDay = false;
      const end = minutes(t.from) + change.minutes;
      t.last = plusDays(t.first, Math.floor(end / 1440));
      t.until = clock(end);
      break;
    }
  }
  t.minutes = length(t);
  return t;
}

export function room(draft: EventTime, uid: string | null): Room {
  const week = otherWeek(draft.first).map((d) => {
    const known = snapshot.week.find((w) => w.date === d.date);
    return { date: d.date, freePercent: known ? known.sun.freePercent : 100 };
  });
  const taken = Object.values(details)
    .filter((d) => d.uid !== uid && !d.content.time.allDay && d.content.time.first === draft.first)
    .map((d) => [minutes(d.content.time.from), minutes(d.content.time.until)] as [number, number]);
  const from = minutes(draft.from);
  const until = from + draft.minutes;
  const clashes = draft.allDay
    ? []
    : Object.values(details)
        .filter((d) => d.uid !== uid && !d.content.time.allDay && d.content.time.first === draft.first)
        .filter((d) => minutes(d.content.time.from) < until && minutes(d.content.time.until) > from)
        .map((d) => d.content.title);
  return { start: Math.min(420, from), end: Math.max(1320, Math.min(1440, until)), taken, clashes, week };
}

export function newTime(date: string): EventTime {
  return time(date, "16:00", "17:00");
}

export function offer(title: string): Offer | null {
  const t = title.toLowerCase();
  const found = [...types_.own, ...types_.catalog].find((x) =>
    x.cues.some((c) => c.length > 2 && t.includes(c.toLowerCase())),
  );
  return found ? { name: found.name, preparations: found.preparations } : null;
}

export function targets(): Target[] {
  return [
    { address: "home", name: "Privat", color: 0xff2e8b57 | 0 },
    { address: "work", name: "Arbeit", color: 0xff3f51b5 | 0 },
  ];
}

export function wholeSeries(old: EventTime, next: EventTime): boolean {
  const same = old.allDay === next.allDay && old.first === next.first && old.last === next.last;
  return (
    (same && (old.allDay || (old.from === next.from && old.until === next.until))) ||
    (old.first === next.first && !old.allDay && !next.allDay)
  );
}

/** The state before the last change, for *Rückgängig*. */
let before: { details: Record<string, EventDetail>; agenda: Day["agenda"] } | null = null;

function remember(): void {
  before = { details: structuredClone(details), agenda: structuredClone(snapshot.agenda) };
}

function placeOnToday(d: EventDetail): void {
  const t = d.content.time;
  const i = snapshot.agenda.findIndex((a) => a.uid === d.uid);
  if (i >= 0) snapshot.agenda.splice(i, 1);
  if (t.first !== TODAY) return;
  snapshot.agenda.push({
    uid: d.uid,
    calendar: d.calendar,
    title: d.content.title,
    slot: t.allDay ? null : { start: t.from, end: t.until },
    place: d.content.place || undefined,
    past: !t.allDay && t.until <= "12:00",
  });
  snapshot.agenda.sort((a, b) => (a.slot?.start ?? "").localeCompare(b.slot?.start ?? ""));
}

const pause = () => new Promise((r) => setTimeout(r, 250));

export async function saveEvent(uid: string, date: string, content: EventContent, whole: boolean): Promise<void> {
  await pause();
  const d = details[uid];
  if (!d) throw "Der Termin ist nicht mehr da.";
  remember();
  if (whole || !d.series) d.content = structuredClone(content);
  else d.exception = true;
  if (whole && d.series) d.content.time.first = d.content.time.last = date;
  if (!whole) {
    for (const p of snapshot.due) if (p.uid === uid && p.eventDate === date) p.eventDate = content.time.first;
  }
  placeOnToday({ ...d, content: whole || !d.series ? d.content : content });
}

export async function createEvent(
  calendar: string,
  content: EventContent,
  rule: string | null,
  _offer: boolean,
): Promise<string> {
  await pause();
  remember();
  const uid = `new-${nextId++}`;
  details[uid] = detail(uid, calendar, content.title, content.time, {
    place: content.place,
    notes: content.notes,
    repeat: rule ? rule.slice(5).toLowerCase() : null,
    series: !!rule,
  });
  details[uid].content.reminders = content.reminders;
  placeOnToday(details[uid]);
  return uid;
}

export async function deleteEvent(uid: string, _date: string, _whole: boolean): Promise<void> {
  await pause();
  remember();
  delete details[uid];
  snapshot.agenda = snapshot.agenda.filter((a) => a.uid !== uid);
}

export async function undoEvent(): Promise<void> {
  await pause();
  if (!before) throw "Da ist nichts mehr rückgängig zu machen.";
  for (const k of Object.keys(details)) delete details[k];
  Object.assign(details, before.details);
  snapshot.agenda = before.agenda;
  before = null;
}

export function openPlace(place: string): void {
  const link = place.split(/\s+/).find((w) => /^https?:\/\//.test(w));
  window.open(link ?? `https://www.openstreetmap.org/search?query=${encodeURIComponent(place)}`, "_blank");
}

/** Earlier places and addresses, as the core would offer them. */
export function placeOffers(title: string): PlaceOffers | null {
  const t = title.trim().toLowerCase();
  if (!t) return null;
  const past = Object.values(details)
    .filter((d) => d.content.place && d.content.title.toLowerCase() === t)
    .map((d) => ({ place: d.content.place, contact: null }));
  if (past.length > 0) return { offers: past, sure: true };
  if (t.includes("arzt"))
    return {
      offers: [
        { place: "Praxis Dr. Berg, Marktplatz 1, 28195 Bremen", contact: "Dr. Berg" },
        { place: "Hausarztpraxis Am Wall 2, 28195 Bremen", contact: "Dr. Sommer" },
      ],
      sure: false,
    };
  if (t.includes("lea")) return { offers: [{ place: "Lindenweg 4, 28205 Bremen", contact: "Lea Meier" }], sure: true };
  return null;
}

let notify: NotifySettings = {
  enabled: false,
  timed: 15,
  allDay: { on: "eve", at: "18:00" },
  birthday: { on: "day", at: "09:00" },
  open: { on: true, at: "18:00" },
};
let startAtLogin = false;

export function notifySettings(): NotifySettings {
  return structuredClone(notify);
}

export function setNotifySettings(n: NotifySettings): void {
  notify = { ...structuredClone(n), enabled: notify.enabled };
}

export function notifyHere(on: boolean): void {
  notify.enabled = on;
}

/** No real code in the preview: only its place. */
export function pairingCode(): string {
  return '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="#fff"/><path d="M1 1h3v3H1zM6 1h3v3H6zM1 6h3v3H1zM6 6h1v1H6z"/></svg>';
}

let startAsked = false;

export function startQuestion(): boolean {
  return !!account.address && !startAsked;
}

export function answerStart(remind: boolean, atLogin: boolean): void {
  if (remind) notify.enabled = true;
  if (atLogin) startAtLogin = true;
  startAsked = true;
}

export function autostart(): boolean {
  return startAtLogin;
}

export function setAutostart(on: boolean): void {
  startAtLogin = on;
}
