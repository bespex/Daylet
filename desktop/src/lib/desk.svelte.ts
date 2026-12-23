// What popover and planner share: the sheet of an event, the note at the bottom with its way back,
// and what is done to the day shown. Each window has a desk of its own; every change is followed by
// a new load, and the other window hears of it through `events-changed`.

import {
  acceptSuggestion,
  addPreparation,
  answerAbsence,
  dismissSuggestion,
  intendPreparation,
  learnType,
  togglePreparation,
} from "./backend";
import type { AbsenceSpan, Day } from "./types";
import type { EventRef } from "./ui/DayList.svelte";
import type { SheetResume, SheetStart } from "./ui/EventSheet.svelte";
import { absenceWords } from "./words";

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

export class Desk {
  toast = $state<Toast | null>(null);
  sheet = $state<Sheet | null>(null);
  #timer: ReturnType<typeof setTimeout> | undefined;
  #day: () => Day | null;
  #load: () => Promise<void>;

  constructor(day: () => Day | null, load: () => Promise<void>) {
    this.#day = day;
    this.#load = load;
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
        this.show(String(e));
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

  toggle = async (id: string): Promise<void> => {
    await togglePreparation(id);
    await this.#load();
  };

  intend = async (id: string, date: string | null): Promise<void> => {
    await intendPreparation(id, date);
    await this.#load();
  };

  accept = async (chosen: number[]): Promise<void> => {
    const s = this.#day()?.suggestion;
    if (!s) return;
    await acceptSuggestion(s.uid, s.date, chosen);
    await this.#load();
    this.show("Übernommen.");
  };

  dismiss = async (): Promise<void> => {
    const s = this.#day()?.suggestion;
    if (!s) return;
    await dismissSuggestion(s.uid, s.date, true);
    await this.#load();
    this.show("Vorschlag ausgeblendet", async () => {
      await dismissSuggestion(s.uid, s.date, false);
      this.toast = null;
      await this.#load();
    });
  };

  /** Free, away? Kept for this one entry; the answer before can be had back. */
  answer = async (s: AbsenceSpan, free: boolean, away: boolean): Promise<void> => {
    await answerAbsence(s.uid, s.date, { free, away });
    await this.#load();
    this.show(`${s.title}: ${absenceWords(free, away)}.`, async () => {
      await answerAbsence(s.uid, s.date, s.answered ? { free: s.free, away: s.away } : null);
      this.toast = null;
      await this.#load();
    });
  };

  add = async (uid: string, date: string, title: string): Promise<void> => {
    await addPreparation(uid, date, title);
    await this.#load();
  };

  learn = async (uid: string, date: string, title: string): Promise<void> => {
    await learnType(uid, date);
    await this.#load();
    this.show(`Als Typ „${title}“ gemerkt.`);
  };
}
