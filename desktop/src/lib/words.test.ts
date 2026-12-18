import { describe, expect, it } from "vitest";
import { clock, dayName, free, hint, phrase, reason, shortDate } from "./words";

describe("words", () => {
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
    expect(hint({ kind: "possible" }, today, today)).toBe("jetzt möglich");
    expect(hint({ kind: "intended", date: today }, today, today)).toBe("für Heute");
    expect(hint({ kind: "dueOnDay" }, today, today)).toBe("heute dran");
    expect(hint({ kind: "lead", lead: "threeDays" }, today, today)).toBe("ab 3 Tagen vorher");
    expect(hint({ kind: "none" }, today, today)).toBe("");
  });

  it("says why it suggests", () => {
    expect(reason({ kind: "contacts" })).toBe("erkannt über Kontakte");
    expect(reason({ kind: "keyword", word: "Arzt" })).toBe("erkannt am Wort „Arzt“");
  });
});
