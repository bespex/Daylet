// How Daylet says things: the sentence under the sun bar, the hints under *Voraus*, dates. The core
// only says what kind of thing it is (app-beschreibung.md §2). German for now; English comes with
// the i18n of the settings.

import type {
  FitKind,
  PartOfDay,
  Chip,
  ChipAnswer,
  Connection,
  Day,
  EventTime,
  Found,
  Hint,
  Hit,
  Lead,
  Phrase,
  Problem,
  Reason,
  SyncStatus,
} from "./types";

const WEEKDAYS = ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"];
const WEEKDAYS_LONG = ["Sonntag", "Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag"];
const MONTHS = ["Jan", "Feb", "Mär", "Apr", "Mai", "Jun", "Jul", "Aug", "Sep", "Okt", "Nov", "Dez"];
const MONTHS_LONG = [
  "Januar",
  "Februar",
  "März",
  "April",
  "Mai",
  "Juni",
  "Juli",
  "August",
  "September",
  "Oktober",
  "November",
  "Dezember",
];

function parse(date: string): Date {
  const [y, m, d] = date.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** "Mo", "Di", … */
export function weekday(date: string): string {
  return WEEKDAYS[parse(date).getDay()];
}

/** Saturday or Sunday: marked softly wherever days stand side by side. */
export function weekend(date: string): boolean {
  const d = parse(date).getDay();
  return d === 0 || d === 6;
}

/** "17" */
export function dayOfMonth(date: string): string {
  return String(parse(date).getDate());
}

/** "Do, 17.12." */
export function shortDate(date: string): string {
  const d = parse(date);
  return `${WEEKDAYS[d.getDay()]}, ${d.getDate()}.${d.getMonth() + 1}.`;
}

/** "Mittwoch, 16. Dezember" */
export function longDate(date: string): string {
  return parse(date).toLocaleDateString("de-DE", { weekday: "long", day: "numeric", month: "long" });
}

/** `YYYY-MM-DD` of a local date. */
export function iso(d: Date): string {
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

/** The day `days` later (or earlier). */
export function shift(date: string, days: number): string {
  const d = parse(date);
  d.setDate(d.getDate() + days);
  return iso(d);
}

/** The first of the month `months` later (or earlier). */
export function shiftMonth(date: string, months: number): string {
  const d = parse(date);
  return iso(new Date(d.getFullYear(), d.getMonth() + months, 1));
}

/** "Montag", "Dienstag", … */
export function weekdayLong(date: string): string {
  return WEEKDAYS_LONG[parse(date).getDay()];
}

/** Behind the weekday in the head: "18. Dez"; another year is added ("5. Jan 2027"). */
export function headDate(date: string, today: string): string {
  const d = parse(date);
  const year = d.getFullYear() !== parse(today).getFullYear() ? ` ${d.getFullYear()}` : "";
  return `${d.getDate()}. ${MONTHS[d.getMonth()]}${year}`;
}

/** "14.–20. Dez", over a month's end "28. Dez – 3. Jan". */
export function weekRange(first: string, last: string): string {
  const a = parse(first);
  const b = parse(last);
  return a.getMonth() === b.getMonth()
    ? `${a.getDate()}.–${b.getDate()}. ${MONTHS[b.getMonth()]}`
    : `${a.getDate()}. ${MONTHS[a.getMonth()]} – ${b.getDate()}. ${MONTHS[b.getMonth()]}`;
}

/** "Januar 2027" */
export function month(date: string): string {
  const d = parse(date);
  return `${MONTHS_LONG[d.getMonth()]} ${d.getFullYear()}`;
}

/** "Jan", "Feb", … for 1 to 12. */
export function monthShort(m: number): string {
  return MONTHS[m - 1];
}

/** "Freitag, 18. Dezember"; another year is added. */
export function longDay(date: string, today: string): string {
  const d = parse(date);
  const year = d.getFullYear() !== parse(today).getFullYear() ? ` ${d.getFullYear()}` : "";
  return `${weekdayLong(date)}, ${d.getDate()}. ${MONTHS_LONG[d.getMonth()]}${year}`;
}

/** "Heute", "Morgen" or the weekday: how one would say it. */
export function spokenDay(date: string, today: string): string {
  if (date === today) return "Heute";
  if (date === shift(today, 1)) return "Morgen";
  return weekdayLong(date);
}

/** Beside "Heute" the whole date, beside "Mittwoch" the rest of it: "23. Dezember". */
export function whichDay(date: string, today: string): string {
  const long = longDay(date, today);
  return spokenDay(date, today) === weekdayLong(date) ? long.slice(long.indexOf(", ") + 2) : long;
}

/** "Sa 19. Dez" */
export function dayAndMonth(date: string, today: string): string {
  return `${weekday(date)} ${headDate(date, today)}`;
}

/** The short form beside the sentence under the bar: "3 offen", "schattenfrei". */
export function shadowShort(open: number): string {
  return open === 0 ? "schattenfrei" : `${open} offen`;
}

/** Minutes since midnight as "14:30". */
export function clockOf(minutes: number): string {
  return `${String(Math.floor(minutes / 60)).padStart(2, "0")}:${String(minutes % 60).padStart(2, "0")}`;
}

/** "14:30" as minutes since midnight. */
export function minuteOf(hhmm: string): number {
  const [h, m] = hhmm.split(":").map(Number);
  return h * 60 + m;
}

/** "Heute", "Morgen" or "Do 17." – the target of ↑ and of a resolution. */
export function dayName(date: string, today: string): string {
  if (date === today) return "Heute";
  const tomorrow = parse(today);
  tomorrow.setDate(tomorrow.getDate() + 1);
  if (parse(date).getTime() === tomorrow.getTime()) return "Morgen";
  return `${weekday(date)} ${dayOfMonth(date)}.`;
}

/** "16" for 16:00, "15:30" otherwise. */
export function clock(hhmm: string): string {
  const [h, m] = hhmm.split(":");
  return m === "00" ? String(Number(h)) : `${Number(h)}:${m}`;
}

/** "den ganzen Tag frei", "frei bis 11" from the frame's start, "frei ab 15:30" to its end, else "frei 12:40–14:30". */
export function free(from: string, until: string, frameStart: number, frameEnd: number): string {
  const minutes = (hhmm: string) => {
    const [h, m] = hhmm.split(":").map(Number);
    return h * 60 + m;
  };
  if (minutes(from) <= frameStart && minutes(until) >= frameEnd) return "den ganzen Tag frei";
  if (minutes(from) <= frameStart) return `frei bis ${clock(until)}`;
  if (minutes(until) >= frameEnd) return `frei ab ${clock(from)}`;
  return `frei ${clock(from)}–${clock(until)}`;
}

/** The sentence under the bar. `today` changes "Kaum Luft heute" and the like. */
export function phrase(p: Phrase, today: boolean): string {
  switch (p.kind) {
    case "wholeDay":
      return "Ganzer Tag frei";
    case "mostlyFree":
      return "Fast ganzer Tag frei";
    case "freeFrom":
      if (p.part === "afternoon") return `Freier Nachmittag ab ${clock(p.from)} Uhr`;
      if (p.part === "evening") return `Freier Abend ab ${clock(p.from)} Uhr`;
      return `Ab ${clock(p.from)} Uhr alles frei`;
    case "freeUntil":
      // "Vormittag" only when it is one: free until early afternoon at most
      return p.part === "morning" && p.until <= "13:00"
        ? `Vormittag frei bis ${clock(p.until)} Uhr`
        : `Frei bis ${clock(p.until)} Uhr`;
    case "freeBetween":
      return `Frei von ${clock(p.from)} bis ${clock(p.until)} Uhr`;
    case "busy":
      return today ? "Kaum Luft heute" : "Kaum Luft";
    case "dayOver":
      return "";
  }
}

/** "noch 2 Schatten offen" */
export function shadowCount(open: number): string {
  return open === 0 ? "schattenfrei" : `noch ${open} Schatten offen`;
}

/** The leads in the order they are offered. */
export const LEADS: Lead[] = ["sameDay", "dayBefore", "threeDays", "oneWeek"];

export function leadLabel(lead: Lead): string {
  switch (lead) {
    case "sameDay":
      return "am Tag";
    case "dayBefore":
      return "am Vortag";
    case "threeDays":
      return "ab 3 Tagen vorher";
    case "oneWeek":
      return "ab 1 Woche vorher";
  }
}

/** The small note behind a preparation under *Voraus*; empty for none. */
export function hint(h: Hint, today: string): string {
  switch (h.kind) {
    case "none":
      return "";
    case "intended":
      return `für ${dayName(h.date, today)}`;
    case "possible":
      return "jetzt möglich";
    case "lead":
      return leadLabel(h.lead);
  }
}

/** Why Daylet suggests something: „erkannt über Kontakte“. */
export function reason(r: Reason): string {
  switch (r.kind) {
    case "contacts":
      return "erkannt über Kontakte";
    case "calendar":
      return "erkannt über den Kalender";
    case "keyword":
      return `erkannt am Wort „${r.word}“`;
  }
}

/** On the chip of an event: "Reise?", "Frei oder weg?" while Daylet asks, then "Reise · weg", "Frei". */
export function chipLabel(c: Chip): string {
  if (c.open) return c.typeName ? `${c.typeName}?` : "Frei oder weg?";
  const parts = [c.typeName, c.span?.free ? "frei" : null, c.span?.away ? "weg" : null].filter((x) => x !== null);
  const label = parts.join(" · ");
  return label.charAt(0).toUpperCase() + label.slice(1);
}

/** When the event of a chip is: its days, or its day and time. */
export function chipWhen(c: Chip, today: string): string {
  if (c.span) return spanDays(c.span, today);
  return dayAndMonth(c.date, today) + (c.slot ? `, ${c.slot.start}` : "");
}

/** When and where a hit of the search is. */
export function hitLine(h: Hit, today: string): string {
  const days = h.until
    ? spanDays({ date: h.date, until: h.until }, today)
    : dayAndMonth(h.date, today) + (h.slot ? `, ${h.slot.start}` : "");
  return h.place ? `${days} · ${h.place}` : days;
}

/** What else a hit has to say: the preparation that was found, when a series was on last. */
export function hitMore(h: Hit, today: string): string {
  const last = h.last && `zuletzt ${dayAndMonth(h.last, today)}`;
  return [h.preparation && `Vorher: ${h.preparation}`, last].filter(Boolean).join(" · ");
}

/** Nothing fits, and where it was looked for. */
export function foundNothing(f: Found): string {
  const range = f.from && f.to ? ` von ${month(f.from)} bis ${month(f.to)}` : "";
  return `Nichts gefunden${range}.`;
}

/** How much later the same event comes again. */
export function laterStep(step: Chip["later"][number]["step"]): string {
  return { fourWeeks: "In 4 Wochen", threeMonths: "In 3 Monaten", sixMonths: "In 6 Monaten", oneYear: "In 1 Jahr" }[
    step
  ];
}

/** How much else is on in the time of an entry. */
export function duringCount(n: number): string {
  if (n === 0) return "Sonst nichts in dieser Zeit";
  return n === 1 ? "1 Termin in dieser Zeit" : `${n} Termine in dieser Zeit`;
}

/** What the answer to a chip was. */
export function chipSaid(c: Chip, a: ChipAnswer): string {
  const absence = c.span ? absenceWords(a.free, a.away) : null;
  if (!c.typeName) return `${c.title}: ${absence}.`;
  const type = a.fits ? "Übernommen" : `„${c.typeName}“ passt nicht`;
  return `${[type, absence].filter(Boolean).join(", ")}.`;
}

/** What went wrong with the account, and what to do about it. */
export function problem(p: Problem): string {
  switch (p.kind) {
    case "address":
      return "Diese Adresse geht nicht. Sie muss mit https:// beginnen.";
    case "network":
      return "Der Server ist nicht erreichbar. Prüfe die Adresse und deine Internetverbindung.";
    case "unauthorized":
      return "Benutzername oder Passwort stimmt nicht. Viele Anbieter verlangen ein eigenes Anwendungspasswort.";
    case "notFound":
      return "Unter dieser Adresse gibt es keinen Kalender. Dein Anbieter nennt die Adresse für CalDAV.";
    case "noLists":
      return "Dein Anbieter lässt Daylet keine Aufgabenlisten anlegen. Lege dort zwei Aufgabenlisten mit den Namen „Daylet“ und „Daylet · Typen“ an, dann findet Daylet sie.";
    case "keyring":
      return "Der Schlüsselbund ist gesperrt oder nicht erreichbar. Entsperre ihn und versuch es noch einmal.";
    case "server":
      return `Der Server antwortet anders als erwartet (${p.detail}).`;
    case "storage":
      return `Daylet konnte das nicht speichern (${p.detail}).`;
  }
}

/** The account's state in *Verbindungen*. */
export function connectionState(c: Connection): string {
  const read = c.readOn && c.readAt ? `${shortDate(c.readOn)} um ${c.readAt} Uhr` : "";
  if (c.reading)
    return c.saved ? `Du siehst den Stand von ${read}. Daylet aktualisiert ihn gerade …` : "Termine werden geladen …";
  if (c.readingContacts)
    return `Termine geladen ${read}. Kontakte und Geburtstage werden noch geladen, das kann beim ersten Mal dauern …`;
  if (c.problem) return problem(c.problem) + (read ? ` Du siehst den Stand von ${read}.` : "");
  if (!read) return "Noch nicht geladen.";
  if (c.missed.length)
    return `Geladen ${read}, bis auf ${listed(c.missed)}: Der Server hat dafür nicht geantwortet, dort siehst du den Stand davor. Daylet versucht es in 15 Minuten wieder.`;
  return `Geladen ${read}. Daylet lädt alle 15 Minuten neu.`;
}

/** How the sync goes, below the account. */
export function syncState(s: SyncStatus): string {
  const last = s.on && s.at ? `${shortDate(s.on)} um ${s.at} Uhr` : "";
  if (s.problem) {
    const waiting =
      s.waiting === 0 ? "" : s.waiting === 1 ? " Eine Änderung wartet." : ` ${s.waiting} Änderungen warten.`;
    return problem(s.problem) + waiting + (last ? ` Zuletzt abgeglichen ${last}.` : "");
  }
  return last ? `Abgeglichen ${last}.` : "Noch nicht abgeglichen.";
}

/** „Privat, Arbeit und Geburtstage“ */
export function listed(names: string[]): string {
  const quoted = names.map((n) => `„${n}“`);
  return quoted.length < 2 ? quoted.join("") : `${quoted.slice(0, -1).join(", ")} und ${quoted.at(-1)}`;
}

/** The same in the status bar; a state of another day than `today` names it. */
export function connectionShort(c: Connection | null, today?: string): string {
  if (!c) return "";
  if (!c.address) return "Beispieldaten · Kalender verbinden";
  const name = c.provider ?? "CalDAV";
  const day = c.readOn && today && c.readOn !== today ? `${shortDate(c.readOn)}, ` : "";
  const state = `${name} · Stand ${day}${c.readAt} Uhr`;
  if (c.saved && c.reading) return `${state}, wird aktualisiert …`;
  if (c.problem) return c.readAt ? state : `${name} · nicht geladen`;
  if (!c.readAt) return `${name} · lädt …`;
  return c.missed.length ? `${name} · nicht alles aktuell` : `${name} · aktuell`;
}

/** `#rrggbb` of a colour as Android writes it (ARGB, signed). */
export function argb(color: number | null): string | null {
  return color === null ? null : `#${((color >>> 0) & 0xffffff).toString(16).padStart(6, "0")}`;
}

/** Under an appointment of the day: "bis 15:30 · Marktplatz 1"; a birthday says it in its title. */
export function below(a: Day["agenda"][number], today: string): string {
  let time: string | null;
  if (!a.calendar && !a.slot) time = null;
  else if (!a.slot) time = "ganztägig" + (a.later ? ` bis ${dayAndMonth(a.later.date, today)}` : "");
  else if (a.later) time = `bis ${dayAndMonth(a.later.date, today)}, ${a.later.time}`;
  else if (a.slot.start === a.slot.end) time = null;
  else time = `bis ${a.slot.end}`;
  const place = (a.place ?? "").split("\n")[0].trim();
  return [time, place || null, a.paused ? "pausiert, du hast frei" : null].filter(Boolean).join(" · ");
}

/** The days of an entry: "Mo 21. Dez – So 3. Jan", or the one day. */
export function spanDays(s: { date: string; until: string }, today: string): string {
  const first = dayAndMonth(s.date, today);
  return s.until === s.date ? first : `${first} – ${dayAndMonth(s.until, today)}`;
}

/** What was said about an entry: "frei und weg", "frei", "weg", "weder frei noch weg". */
export function absenceWords(free: boolean, away: boolean): string {
  if (free && away) return "frei und weg";
  return free ? "frei" : away ? "weg" : "weder frei noch weg";
}

// ---- the sheet of an event ----------------------------------------------------------------------

/** "Heute, 14:30 – 15:30", "Morgen, ganztägig", "Freitag, 22:00 – Sa 19. Dez, 07:00" */
export function when(t: EventTime, today: string): string {
  const day = spokenDay(t.first, today);
  const last = dayAndMonth(t.last, today);
  if (t.allDay) return t.last === t.first ? `${day}, ganztägig` : `${day} bis ${last}`;
  if (t.first !== t.last) return `${day}, ${t.from} – ${last}, ${t.until}`;
  if (t.from === t.until) return `${day}, ${t.from}`;
  return `${day}, ${t.from} – ${t.until}`;
}

/** "45 Min", "1 Std", "1 Std 30 Min" */
export function length(minutes: number): string {
  const parts: string[] = [];
  if (Math.floor(minutes / 60) > 0) parts.push(`${Math.floor(minutes / 60)} Std`);
  if (minutes % 60 > 0 || minutes === 0) parts.push(`${minutes % 60} Min`);
  return parts.join(" ");
}

/** "jeden Freitag": a series, as the core names it. */
export function repeats(kind: string, date: string): string {
  switch (kind) {
    case "daily":
      return "jeden Tag";
    case "weekly":
      return `jeden ${weekdayLong(date)}`;
    case "monthly":
      return "jeden Monat";
    case "yearly":
      return "jedes Jahr";
    default:
      return "wiederholt sich";
  }
}

/** "Alle Freitage": the whole series as a choice. */
export function wholeSeries(kind: string, date: string): string {
  if (kind === "daily") return "Alle Tage";
  if (kind === "weekly") return `Alle ${weekdayLong(date)}e`;
  return "Alle Termine der Serie";
}

/** "wöchentlich": the repetition of a new event, by its `RRULE`. */
export function rule(r: string | null): string {
  switch (r) {
    case "FREQ=DAILY":
      return "täglich";
    case "FREQ=WEEKLY":
      return "wöchentlich";
    case "FREQ=MONTHLY":
      return "monatlich";
    case "FREQ=YEARLY":
      return "jährlich";
    default:
      return "wiederholt sich nie";
  }
}

/** A reminder before a timed event: "zum Beginn", "15 Minuten vorher", "1 Tag vorher". */
export function before(minutes: number | null): string {
  if (minutes === null) return "keine";
  if (minutes === 0) return "zum Beginn";
  if (minutes % 1440 === 0) return minutes === 1440 ? "1 Tag vorher" : `${minutes / 1440} Tage vorher`;
  if (minutes % 60 === 0) return minutes === 60 ? "1 Stunde vorher" : `${minutes / 60} Stunden vorher`;
  return `${minutes} Minuten vorher`;
}

/** A reminder before an all-day event, counted from its midnight: "am Vortag, 18:00". */
export function beforeDay(minutes: number): string {
  const days = Math.floor((minutes + 1439) / 1440);
  const at = clockOf(((-minutes % 1440) + 1440) % 1440);
  if (days <= 0) return `am Tag, ${at}`;
  if (days === 1) return `am Vortag, ${at}`;
  if (days === 7) return `1 Woche vorher, ${at}`;
  return `${days} Tage vorher, ${at}`;
}

/** Below the bar an event is placed on: whether it fits there. `now` as "YYYY-MM-DD" and "HH:MM". */
export function fit(t: EventTime, clashes: string[], today: string, now: string): string {
  if (t.last < today) return "Dieser Tag ist schon vorbei.";
  if (t.allDay) return "";
  if (t.last < today || (t.last === today && t.until <= now)) return "Diese Zeit ist schon vorbei.";
  if (clashes.length > 0) return `Überschneidet sich mit: ${clashes.join(", ")}`;
  return "Passt, da ist frei.";
}

/** Where an offered place comes from: "Dr. Berg, aus dem Adressbuch", "wie schon einmal". */
export function placeSource(contact: string | null): string {
  return contact ? `${contact}, aus dem Adressbuch` : "wie schon einmal";
}

/** "am Vorabend", "am Tag", "nie" */
export function noticeDay(on: string): string {
  return on === "eve" ? "am Vorabend" : on === "day" ? "am Tag" : "nie";
}

/** The ISO week a date lies in. */
export function weekNumber(date: string): number {
  const [y, m, d] = date.split("-").map(Number);
  const t = new Date(Date.UTC(y, m - 1, d));
  t.setUTCDate(t.getUTCDate() + 4 - (t.getUTCDay() || 7));
  return Math.ceil(((t.getTime() - Date.UTC(t.getUTCFullYear(), 0, 1)) / 86_400_000 + 1) / 7);
}

/** The parts of the day at zoom level T (as Words.kt and Model.kt); `from`, `to` in minutes. */
export const PHASES: Record<PartOfDay, { label: string; range: string; from: number; to: number }> = {
  morning: { label: "Morgens", range: "06–12", from: 360, to: 720 },
  afternoon: { label: "Nachmittags", range: "12–18", from: 720, to: 1080 },
  evening: { label: "Abends", range: "18–24", from: 1080, to: 1440 },
};

/** The part of the day at a minute since midnight; the night before six counts to the morning. */
export function phaseAt(minutes: number): PartOfDay {
  if (minutes < 720) return "morning";
  return minutes < 1080 ? "afternoon" : "evening";
}

/** The line under the three cards. */
export function phaseMood(phase: PartOfDay, count: number): string {
  if (count === 0)
    return { morning: "Ruhige Morgensonne", afternoon: "Goldener Nachmittag", evening: "Stiller Mondabend" }[phase];
  const mood = { morning: "Morgensonne", afternoon: "Abendsonne", evening: "Nacht & Mond" }[phase];
  return `${mood} · ${count === 1 ? "1 Termin" : `${count} Termine`}`;
}

/** A part of the day with nothing in it. */
export function phaseCalm(phase: PartOfDay): [string, string] {
  return {
    morning: ["Offene Morgensonne", "Kein Termin am Morgen — Zeit für einen ruhigen Start."],
    afternoon: [
      "Goldener Nachmittag",
      "Zwischen 12 und 18 Uhr steht nichts im Kalender. Viel Licht und Raum für Spontanes.",
    ],
    evening: ["Stille Nacht & Mond", "Keine Termine am Abend — der Tag darf ruhig ausklingen."],
  }[phase] as [string, string];
}

/** A free stretch of a part of the day; `last`: after its last appointment. */
export function phaseFree(phase: PartOfDay, from: number, until: number, last: boolean): [string, string] {
  const word = { morning: "freie Morgensonne", afternoon: "freie Abendsonne", evening: "ruhiger Abend" }[phase];
  const at = (m: number) => clockOf(m % 1440);
  return [last ? `Ab ${at(from)} Uhr` : `${at(from)}–${at(until)}`, `${length(until - from)} ${word}`];
}

/** What the planner can look for: the windows of the day, as on the phone. */
export const FITS: Record<FitKind, string> = {
  morning: "Morgen",
  afternoon: "Nachmittag",
  evening: "Abend",
  wholeDay: "Ganzer Tag",
};

/** "12 Tage passen": how many days ahead are what was looked for. */
export function hits(count: number): string {
  return count === 0 ? "Kein Tag passt" : count === 1 ? "1 Tag passt" : `${count} Tage passen`;
}
