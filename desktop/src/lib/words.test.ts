import { describe, expect, it } from "vitest";
import {
  chipLabel,
  chipSaid,
  weekend,
  before,
  beforeDay,
  fit,
  foundNothing,
  hitLine,
  hitMore,
  laterStep,
  length,
  repeats,
  rule,
  when,
  wholeSeries,
  argb,
  below,
  clock,
  connectionShort,
  connectionState,
  dayName,
  free,
  headDate,
  hint,
  phrase,
  reason,
  shift,
  shiftMonth,
  shortDate,
  syncState,
  weekRange,
  whichDay,
  phaseAt,
  PHASES,
} from "./words";
import type { Chip, Found, Hit } from "./types";

describe("words", () => {
  it("names dates in the head and the month", () => {
    expect(headDate("2026-12-18", "2026-12-16")).toBe("18. Dez");
    expect(headDate("2027-01-05", "2026-12-16")).toBe("5. Jan 2027");
    expect(weekRange("2026-12-14", "2026-12-20")).toBe("14.–20. Dez");
    expect(weekRange("2026-12-28", "2027-01-03")).toBe("28. Dez – 3. Jan");
    expect(whichDay("2026-12-16", "2026-12-16")).toBe("Mittwoch, 16. Dezember");
    expect(whichDay("2026-12-18", "2026-12-16")).toBe("18. Dezember");
  });

  it("counts days and months over their ends", () => {
    expect(shift("2026-12-31", 1)).toBe("2027-01-01");
    expect(shift("2026-03-01", -1)).toBe("2026-02-28");
    expect(shiftMonth("2026-12-16", 1)).toBe("2027-01-01");
    expect(shiftMonth("2026-01-31", -1)).toBe("2025-12-01");
  });

  it("says under an appointment until when and where", () => {
    const at = { title: "Zahnarzt", calendar: "home", past: false };
    expect(
      below({ ...at, slot: { start: "14:30", end: "15:30" }, place: "Marktplatz 1\nAltstadt" }, "2026-12-16"),
    ).toBe("bis 15:30 · Marktplatz 1");
    expect(below({ ...at, slot: null }, "2026-12-16")).toBe("ganztägig");
    expect(
      below(
        { ...at, slot: { start: "22:00", end: "23:59" }, later: { date: "2026-12-17", time: "07:00" } },
        "2026-12-16",
      ),
    ).toBe("bis Do 17. Dez, 07:00");
    // a birthday says it in its title
    expect(below({ title: "Leas Geburtstag", slot: null, past: false }, "2026-12-16")).toBe("");
  });

  it("writes full hours short", () => {
    expect(clock("16:00")).toBe("16");
    expect(clock("15:30")).toBe("15:30");
    expect(clock("08:30")).toBe("8:30");
  });

  it("names a free stretch by its open end", () => {
    expect(free("07:00", "11:00", 420, 1320)).toBe("frei bis 11");
    expect(free("15:30", "22:00", 420, 1320)).toBe("frei ab 15:30");
    expect(free("07:00", "22:00", 420, 1320)).toBe("den ganzen Tag frei");
    expect(free("12:40", "14:30", 420, 1320)).toBe("frei 12:40–14:30");
  });

  it("names the sentence of the day", () => {
    expect(phrase({ kind: "freeFrom", from: "16:00", part: "afternoon" }, true)).toBe("Freier Nachmittag ab 16 Uhr");
    expect(phrase({ kind: "freeFrom", from: "11:00", part: "morning" }, false)).toBe("Ab 11 Uhr alles frei");
    expect(phrase({ kind: "freeUntil", until: "12:30", part: "morning" }, false)).toBe("Vormittag frei bis 12:30 Uhr");
    expect(phrase({ kind: "freeUntil", until: "18:00", part: "morning" }, false)).toBe("Frei bis 18 Uhr");
    expect(phrase({ kind: "busy" }, true)).toBe("Kaum Luft heute");
    expect(phrase({ kind: "dayOver" }, true)).toBe("");
  });

  it("names days relative to today", () => {
    expect(dayName("2026-12-16", "2026-12-16")).toBe("Heute");
    expect(dayName("2026-12-17", "2026-12-16")).toBe("Morgen");
    expect(dayName("2026-12-18", "2026-12-16")).toBe("Fr 18.");
    expect(dayName("2027-01-01", "2026-12-31")).toBe("Morgen");
    expect(shortDate("2026-12-17")).toBe("Do, 17.12.");
  });

  it("writes the hints under Voraus", () => {
    const today = "2026-12-16";
    expect(hint({ kind: "possible" }, today)).toBe("jetzt möglich");
    expect(hint({ kind: "intended", date: today }, today)).toBe("für Heute");
    expect(hint({ kind: "lead", lead: "threeDays" }, today)).toBe("ab 3 Tagen vorher");
    expect(hint({ kind: "none" }, today)).toBe("");
  });

  it("says why it suggests", () => {
    expect(reason({ kind: "contacts" })).toBe("erkannt über Kontakte");
    expect(reason({ kind: "keyword", word: "Arzt" })).toBe("erkannt am Wort „Arzt“");
  });

  it("names a chip and what was said to it", () => {
    const span = { uid: "u", date: "2026-12-28", until: "2026-12-30", title: "Reise", answered: false };
    const chip: Chip = {
      ...{ uid: "u", date: "2026-12-28", title: "Reise nach Hamburg", calendar: "c", slot: null, open: true },
      ...{ typeName: "Reise", reason: null, preparations: [], actions: [], during: [], place: "", later: [] },
      span: { ...span, free: false, away: false },
    };
    expect(chipLabel(chip)).toBe("Reise?");
    expect(chipLabel({ ...chip, typeName: null })).toBe("Frei oder weg?");
    const said = { ...chip, open: false, span: { ...span, free: true, away: true } };
    expect(chipLabel(said)).toBe("Reise · frei · weg");
    expect(chipLabel({ ...said, typeName: null })).toBe("Frei · weg");
    expect(chipSaid(chip, { fits: true, free: false, away: true, chosen: [] })).toBe("Übernommen, weg.");
    expect(chipSaid({ ...chip, span: null }, { fits: false, free: false, away: false, chosen: [] })).toBe(
      "„Reise“ passt nicht.",
    );
  });

  it("names the days of a follow-up", () => {
    expect(laterStep("fourWeeks")).toBe("In 4 Wochen");
    expect(laterStep("oneYear")).toBe("In 1 Jahr");
  });

  it("says how the account is doing", () => {
    const c = {
      address: "https://dav.example.org/",
      user: "ich",
      provider: null,
      fixed: false,
      reading: false,
      readingContacts: false,
      missed: [],
      readOn: "2026-12-18",
      readAt: "14:05",
      saved: false,
      problem: null,
      sync: { on: null, at: null, problem: null, waiting: 0 },
    };
    expect(connectionShort(c)).toBe("CalDAV · aktuell");
    expect(connectionState(c)).toContain("Geladen Fr, 18.12. um 14:05 Uhr");
    const offline = { ...c, problem: { kind: "network" as const } };
    expect(connectionShort(offline)).toBe("CalDAV · Stand 14:05 Uhr");
    expect(connectionState(offline)).toContain("Du siehst den Stand von Fr, 18.12. um 14:05 Uhr.");
    expect(connectionShort({ ...offline, readAt: null })).toBe("CalDAV · nicht geladen");
    expect(connectionShort({ ...c, address: null })).toBe("Beispieldaten · Kalender verbinden");
    expect(connectionShort({ ...c, provider: "mailbox.org" })).toBe("mailbox.org · aktuell");
    const kept = { ...c, saved: true, reading: true };
    expect(connectionShort(kept, "2026-12-18")).toBe("CalDAV · Stand 14:05 Uhr, wird aktualisiert …");
    expect(connectionShort(kept, "2026-12-19")).toBe("CalDAV · Stand Fr, 18.12., 14:05 Uhr, wird aktualisiert …");
    expect(connectionState(kept)).toContain("Du siehst den Stand von Fr, 18.12. um 14:05 Uhr.");
    const partly = { ...c, missed: ["Geburtstage", "Gesammelte Adressen"] };
    expect(connectionShort(partly)).toBe("CalDAV · nicht alles aktuell");
    expect(connectionState(partly)).toContain("bis auf „Geburtstage“ und „Gesammelte Adressen“:");
    expect(connectionState({ ...c, readingContacts: true })).toContain("Kontakte und Geburtstage werden noch geladen");
  });

  it("says how the sync is doing", () => {
    const s = { on: "2026-12-18", at: "14:05", problem: null, waiting: 1 };
    expect(syncState({ ...s, on: null, at: null })).toBe("Noch nicht abgeglichen.");
    // what was just changed goes in a moment: nothing to worry about
    expect(syncState(s)).toBe("Abgeglichen Fr, 18.12. um 14:05 Uhr.");
    const offline = { ...s, problem: { kind: "network" as const } };
    expect(syncState(offline)).toContain("Eine Änderung wartet. Zuletzt abgeglichen Fr, 18.12. um 14:05 Uhr.");
    expect(syncState({ ...offline, waiting: 3 })).toContain("3 Änderungen warten.");
  });

  it("turns Android's colours into CSS", () => {
    expect(argb(-12627531)).toBe("#3f51b5");
    expect(argb(null)).toBeNull();
  });
});

describe("the search", () => {
  const h = { date: "2026-12-29", until: null, slot: { start: "09:00", end: "10:00" }, place: "" } as Hit;

  it("says when and where a hit is", () => {
    expect(hitLine(h, "2026-12-25")).toBe("Di 29. Dez, 09:00");
    expect(hitLine({ ...h, slot: null, place: "Hamburg", until: "2026-12-30" }, "2026-12-25")).toBe(
      "Di 29. Dez – Mi 30. Dez · Hamburg",
    );
  });

  it("names the preparation and the last time", () => {
    expect(hitMore({ ...h, preparation: null, last: null }, "2026-12-25")).toBe("");
    expect(hitMore({ ...h, preparation: "Koffer packen", last: "2026-12-18" }, "2026-12-25")).toBe(
      "Vorher: Koffer packen · zuletzt Fr 18. Dez",
    );
  });

  it("says where nothing was found", () => {
    const f = { from: "2024-12-25", to: "2027-12-25" } as Found;
    expect(foundNothing(f)).toBe("Nichts gefunden von Dezember 2024 bis Dezember 2027.");
    expect(foundNothing({ ...f, from: null })).toBe("Nichts gefunden.");
  });
});

describe("the sheet of an event", () => {
  const t = (first: string, from: string, until: string, last = first, allDay = false) => ({
    first,
    last,
    from,
    until,
    allDay,
    minutes: 0,
  });
  it("says when it is", () => {
    expect(when(t("2026-12-16", "14:30", "15:30"), "2026-12-16")).toBe("Heute, 14:30 – 15:30");
    expect(when(t("2026-12-17", "09:00", "10:00", "2026-12-17", true), "2026-12-16")).toBe("Morgen, ganztägig");
    expect(when(t("2026-12-18", "22:00", "07:00", "2026-12-19"), "2026-12-16")).toBe(
      "Freitag, 22:00 – Sa 19. Dez, 07:00",
    );
  });
  it("names lengths and reminders", () => {
    expect(length(45)).toBe("45 Min");
    expect(length(90)).toBe("1 Std 30 Min");
    expect(before(15)).toBe("15 Minuten vorher");
    expect(before(1440)).toBe("1 Tag vorher");
    expect(beforeDay(360)).toBe("am Vortag, 18:00");
    expect(beforeDay(6 * 1440 + 900)).toBe("1 Woche vorher, 09:00");
  });
  it("names a series", () => {
    expect(repeats("weekly", "2026-12-18")).toBe("jeden Freitag");
    expect(wholeSeries("weekly", "2026-12-18")).toBe("Alle Freitage");
    expect(rule(null)).toBe("wiederholt sich nie");
  });
  it("tells whether it fits", () => {
    expect(fit(t("2026-12-16", "14:00", "15:00"), [], "2026-12-16", "12:00")).toBe("Passt, da ist frei.");
    expect(fit(t("2026-12-16", "10:00", "11:00"), [], "2026-12-16", "12:00")).toBe("Diese Zeit ist schon vorbei.");
    expect(fit(t("2026-12-16", "14:00", "15:00"), ["Zahnarzt"], "2026-12-16", "12:00")).toBe(
      "Überschneidet sich mit: Zahnarzt",
    );
  });

  it("divides the day into three parts of six hours", () => {
    expect([360, 719, 720, 1079, 1080, 1439].map(phaseAt)).toEqual([
      "morning",
      "morning",
      "afternoon",
      "afternoon",
      "evening",
      "evening",
    ]);
    // the night has no part of its own
    expect(phaseAt(120)).toBe("morning");
    for (const p of Object.values(PHASES)) expect(p.to - p.from).toBe(360);
  });

  it("knows the weekend", () => {
    expect(["2026-12-18", "2026-12-19", "2026-12-20", "2026-12-21"].map(weekend)).toEqual([false, true, true, false]);
  });
});
