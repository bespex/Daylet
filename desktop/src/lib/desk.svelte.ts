// What popover and planner share: the sheet of an event, the note at the bottom with its way back,
// and what is done to the day shown. Each window has a desk of its own; every change is followed by
// a new load, and the other window hears of it through `events-changed`.

import {
  addPreparation,
  answerAbsence,
  answerChip,
  changePreparation,
  changeTime,
  getEvent,
  getPreparation,
  intendPreparation,
  learnType,
  reach,
  removePreparation,
  restorePreparations,
  settleLost,
  togglePreparation,
  undoChip,
} from "./backend";
import type { AbsenceSpan, Chip, ChipAnswer, Day, Lead, Lost, Preparation } from "./types";
import type { EventRef } from "./ui/DayList.svelte";
import type { SheetResume, SheetStart } from "./ui/EventSheet.svelte";
import { friendlyError } from "./errors";
import { absenceWords, chipSaid, dayAndMonth } from "./words";

export interface Toast {
  text: string;
  undo?: () => void;
  action?: string;
}

export interface Sheet {
  /** The event on the sheet; missing for a new one. */
  event?: EventRef;
  newOn?: string;
  newAt?: string | null;
  first?: SheetStart;
  resume?: SheetResume;
}

export interface Ways {
  /** Find a free time around a birthday. */
  celebrate: (date: string) => void;
  /** The calendars that rest while the user is free; missing where there is no such page. */
  calendars?: () => void;
}

export class Desk {
  toast = $state<Toast | null>(null);
  sheet = $state<Sheet | null>(null);
  /** The preparation on its sheet, over that of an event if one is open. */
  prep = $state<Preparation | null>(null);
  /** Grows with every change of a preparation: the sheet of its event reads them again. */
  changes = $state(0);
  /** Where a chip leads to outside the day. */
  readonly ways: Ways;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #day: () => Day | null;
  #load: () => Promise<void>;

  constructor(day: () => Day | null, load: () => Promise<void>, ways: Ways) {
    this.#day = day;
    this.#load = load;
    this.ways = ways;
  }

  show = (text: string, undo?: () => void, action = "Rückgängig"): void => {
    this.toast = { text, undo, action };
    this.keepToast(false);
  };

  /** The note stays while the mouse is on it, then a while longer. */
  keepToast = (hold: boolean): void => {
    clearTimeout(this.#timer);
    if (!hold) this.#timer = setTimeout(() => (this.toast = null), this.toast?.undo ? 8000 : 4000);
  };

  openEvent = (event: EventRef, first?: SheetStart, resume?: SheetResume): void => {
    this.toast = null;
    this.sheet = { event, first, resume };
  };

  newEvent = (date: string, at: string | null = null): void => {
    this.toast = null;
    this.sheet = { newOn: date, newAt: at };
  };

  /**
   * The same event again on another day: a new one, laid out like the one of the chip and in its
   * calendar. Without a `date` the month is open to choose the day.
   */
  follow = async (c: Chip, date: string | null): Promise<void> => {
    this.toast = null;
    try {
      const old = c.calendar && (await getEvent(c.calendar, c.uid, c.date, c.slot?.start ?? null));
      if (!old) {
        this.show("Dieser Termin lässt sich nicht wiederholen: Er steht in keinem verbundenen Kalender.");
        return;
      }
      const time = date ? await changeTime(old.content.time, { kind: "day", date }) : old.content.time;
      const next = { title: old.content.title, time, place: old.content.place, notes: "", reminders: [] };
      void reach(time.first);
      const said = { free: false, away: false };
      const target = old.writable ? c.calendar : null;
      this.sheet = {
        newOn: time.first,
        resume: { next, step: "new", rule: null, target, offerTaken: false, said, pickDay: !date },
      };
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  /** Written: the sheet goes, the day is read again, and the change can be taken back. */
  written = (text: string, undo: () => Promise<void>): void => {
    this.sheet = null;
    void this.#load();
    this.show(text, async () => {
      this.toast = null;
      try {
        await undo();
        this.show("Rückgängig gemacht.");
      } catch (e) {
        this.show(friendlyError(e));
      }
      await this.#load();
    });
  };

  closed = (lost: { text: string; resume: SheetResume } | null): void => {
    const was = this.sheet;
    this.sheet = null;
    if (lost && was)
      this.show(
        lost.text,
        () => {
          this.toast = null;
          this.sheet = { ...was, resume: lost.resume };
        },
        "Zurückholen",
      );
  };

  /** The day, and the sheet of an event if one is open. */
  #reload(): Promise<void> {
    this.changes++;
    return this.#load();
  }

  toggle = async (id: string): Promise<void> => {
    try {
      await togglePreparation(id);
      await this.#load();
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  intend = async (id: string, date: string | null): Promise<void> => {
    try {
      await intendPreparation(id, date);
      await this.#load();
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  /** All that a chip asked is answered; it can be had back as a whole. */
  answerChip = async (c: Chip, a: ChipAnswer): Promise<void> => {
    try {
      await answerChip(c.uid, c.date, a);
    } catch (e) {
      this.show(friendlyError(e));
      return;
    }
    await this.#reload();
    this.show(chipSaid(c, a), async () => {
      this.toast = null;
      try {
        await undoChip();
        await this.#reload();
      } catch (e) {
        this.show(friendlyError(e));
      }
    });
  };

  /** Free, away? Kept for this one entry; the answer before can be had back. */
  answer = async (s: AbsenceSpan, free: boolean, away: boolean): Promise<void> => {
    try {
      await answerAbsence(s.uid, s.date, { free, away });
      await this.#reload();
      this.show(`${s.title}: ${absenceWords(free, away)}.`, async () => {
        this.toast = null;
        try {
          await answerAbsence(s.uid, s.date, s.answered ? { free: s.free, away: s.away } : null);
          await this.#reload();
        } catch (e) {
          this.show(friendlyError(e));
        }
      });
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  add = async (uid: string, date: string, title: string, lead: Lead): Promise<void> => {
    try {
      await addPreparation(uid, date, title, lead);
      await this.#load();
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  openPrep = async (id: string): Promise<void> => {
    this.toast = null;
    try {
      this.prep = await getPreparation(id);
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  /** Something on the sheet of the preparation: it counts at once, the sheet stays. */
  changePrep = async (work: (id: string) => Promise<void>): Promise<void> => {
    const id = this.prep?.id;
    if (!id) return;
    try {
      await work(id);
    } catch (e) {
      this.show(friendlyError(e));
    }
    // closed meanwhile (a name is kept on the way out)
    if (this.prep?.id === id) {
      try {
        this.prep = await getPreparation(id);
      } catch (e) {
        this.show(friendlyError(e));
      }
    }
    this.changes++;
    await this.#load();
  };

  renameOrLead = (change: { title?: string; lead?: Lead }): Promise<void> =>
    this.changePrep((id) => changePreparation(id, change));

  removePrep = async (): Promise<void> => {
    const p = this.prep;
    if (!p) return;
    this.prep = null;
    try {
      await removePreparation(p.id);
      this.changes++;
      await this.#load();
      this.#removed(`„${p.title}“ entfernt.`);
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  #removed(text: string): void {
    this.show(text, async () => {
      this.toast = null;
      try {
        await restorePreparations();
        this.changes++;
        await this.#load();
      } catch (e) {
        this.show(friendlyError(e));
      }
    });
  }

  /** Preparations whose event left its day. */
  settle = async (l: Lost, to: string | null): Promise<void> => {
    try {
      await settleLost(l.uid, l.date, to);
      await this.#load();
      if (to) this.show(`Mitgenommen zu ${dayAndMonth(to, this.#day()?.today ?? to)}.`);
      else this.#removed("Vorbereitungen entfernt.");
    } catch (e) {
      this.show(friendlyError(e));
    }
  };

  learn = async (uid: string, date: string, title: string): Promise<void> => {
    try {
      await learnType(uid, date);
      await this.#load();
      this.show(`Als Typ „${title}“ gemerkt.`);
    } catch (e) {
      this.show(friendlyError(e));
    }
  };
}
