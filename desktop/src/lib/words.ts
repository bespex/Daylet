// How Daylet says things: the sentence under the sun bar, the hints under *Voraus*, dates. The core
// only says what kind of thing it is (app-beschreibung.md §2). German for now; English comes with
// the i18n of the settings.

import type { Connection, Hint, Lead, Phrase, Problem, Reason } from "./types";

const WEEKDAYS = ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"];

function parse(date: string): Date {
  const [y, m, d] = date.split("-").map(Number);
  return new Date(y, m - 1, d);
}

/** "Mo", "Di", … */
export function weekday(date: string): string {
  return WEEKDAYS[parse(date).getDay()];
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
export function hint(h: Hint, viewed: string, today: string): string {
  switch (h.kind) {
    case "none":
      return "";
    case "intended":
      return `für ${dayName(h.date, today)}`;
    case "dueOnDay":
      return viewed === today ? "heute dran" : "an diesem Tag dran";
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
  if (c.reading) return "Wird geladen …";
  const read = c.readOn && c.readAt ? `${shortDate(c.readOn)} um ${c.readAt} Uhr` : "";
  if (c.problem) return problem(c.problem) + (read ? ` Du siehst den Stand von ${read}.` : "");
  return read ? `Geladen ${read}. Daylet lädt alle 15 Minuten neu.` : "Noch nicht geladen.";
}

/** The same in the status bar. */
export function connectionShort(c: Connection | null): string {
  if (!c) return "";
  if (!c.address) return "Beispieldaten · Kalender verbinden";
  if (c.problem) return c.readAt ? `CalDAV · Stand ${c.readAt} Uhr` : "CalDAV · nicht geladen";
  return c.readAt ? "CalDAV · aktuell" : "CalDAV · lädt …";
}

/** `#rrggbb` of a colour as Android writes it (ARGB, signed). */
export function argb(color: number | null): string | null {
  return color === null ? null : `#${((color >>> 0) & 0xffffff).toString(16).padStart(6, "0")}`;
}
