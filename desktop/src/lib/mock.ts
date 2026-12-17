// The browser preview's answers: the click dummy's Wednesday, 16 December 2026, as the core
// computes it (src-tauri/src/view.rs, Data::example). Only today is filled; other days show their
// sun line and *Voraus*. Ticks and resolutions change the snapshot until the page reloads.

import type { Day } from "./types";

const TODAY = "2026-12-16";

const snapshot: Day = {
  date: TODAY,
  today: TODAY,
  weekNumber: 51,
  week: [
    {
      date: "2026-12-14",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 0,
      agenda: [],
    },
    {
      date: "2026-12-15",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 0,
      agenda: [],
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
    },
    {
      date: "2026-12-17",
      sun: { frameStart: 420, frameEnd: 1320, busy: [[960, 990]], freePercent: 96, phrase: { kind: "mostlyFree" } },
      open: 1,
      agenda: ["Müllabfuhr (Restmüll)", "16:00 Kurzes Telefonat"],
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
    },
    {
      date: "2026-12-20",
      sun: { frameStart: 420, frameEnd: 1320, busy: [], freePercent: 100, phrase: { kind: "wholeDay" } },
      open: 1,
      agenda: [],
    },
  ],
  agenda: [
    { title: "Projekt-Sync", slot: { start: "10:00", end: "11:00" }, past: true },
    { title: "Zahnarzt", slot: { start: "14:30", end: "15:30" }, past: false },
  ],
  due: [
    {
      id: "p1",
      title: "Versichertenkarte & Befund einstecken",
      done: false,
      event: "Zahnarzt",
      eventDate: TODAY,
      intended: false,
    },
    {
      id: "p2",
      title: "Tonne an die Straße stellen",
      done: false,
      event: "Müllabfuhr (Restmüll)",
      eventDate: "2026-12-17",
      intended: false,
    },
    {
      id: "p3",
      title: "Bahnticket herunterladen",
      done: false,
      event: "Kurzreise nach Hamburg",
      eventDate: "2026-12-18",
      intended: true,
    },
  ],
  ahead: [
    {
      title: "Müllabfuhr (Restmüll)",
      date: "2026-12-17",
      slot: null,
      open: 1,
      preparations: [{ id: "p2", title: "Tonne an die Straße stellen", done: false, hint: { kind: "dueOnDay" } }],
    },
    {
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
      title: "Leas Geburtstag",
      date: "2026-12-19",
      slot: { start: "18:00", end: "22:00" },
      open: 2,
      preparations: [
        { id: "g1", title: "Geschenk besorgen", done: false, hint: { kind: "possible" } },
        { id: "g2", title: "Glückwunsch vorbereiten", done: false, hint: { kind: "none" } },
      ],
    },
    {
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

export function day(date?: string): Day {
  const copy: Day = structuredClone(snapshot);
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
