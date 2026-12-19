// The only way the interface reaches the app. In Tauri it calls the commands of src-tauri; in the
// browser preview (`npm run dev`) the mock answers, so the view runs without Tauri.

import type { Calendars, Connection, Day, DayChoice, TypeEdit, Types } from "./types";
import * as mock from "./mock";

const inTauri = "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

/** The view of a day, or of today. */
export function getDay(date?: string): Promise<Day> {
  return inTauri ? call<Day>("day", { date: date ?? null }) : Promise.resolve(mock.day(date));
}

/** The days of the month a date lies in, with their free time. */
export function getMonth(date: string): Promise<DayChoice[]> {
  return inTauri ? call<DayChoice[]>("month", { date }) : Promise.resolve(mock.month(date));
}

/** Tick or untick a preparation. */
export function togglePreparation(id: string): Promise<void> {
  return inTauri ? call("toggle_preparation", { id }) : Promise.resolve(mock.toggle(id));
}

/** Resolve a preparation for a day (↑), or take it back (null). */
export function intendPreparation(id: string, date: string | null): Promise<void> {
  return inTauri ? call("intend_preparation", { id, date }) : Promise.resolve(mock.intend(id, date));
}

/** Accept the suggestion for an event with the chosen preparations (indices). */
export function acceptSuggestion(uid: string, date: string, chosen: number[]): Promise<void> {
  return inTauri ? call("accept_suggestion", { uid, date, chosen }) : Promise.resolve(mock.accept(uid, chosen));
}

/** Ignore a suggestion, or take that back (the undo). */
export function dismissSuggestion(uid: string, date: string, dismissed: boolean): Promise<void> {
  return inTauri ? call("dismiss_suggestion", { uid, date, dismissed }) : Promise.resolve(mock.dismiss(dismissed));
}

/** A freely typed preparation for an event. */
export function addPreparation(uid: string, date: string, title: string): Promise<void> {
  return inTauri ? call("add_preparation", { uid, date, title }) : Promise.resolve(mock.add(uid, title));
}

/** Remember an event as a type, with its preparations. */
export function learnType(uid: string, date: string): Promise<void> {
  return inTauri ? call("learn_type", { uid, date }) : Promise.resolve(mock.learn(uid));
}

/** Own types and the catalog types not taken over yet. */
export function getTypes(): Promise<Types> {
  return inTauri ? call<Types>("types") : Promise.resolve(mock.types());
}

/** Change an own type or take a catalog type over. */
export function editType(edit: TypeEdit): Promise<void> {
  return inTauri ? call("edit_type", { edit }) : Promise.resolve(mock.editType(edit));
}

/** The account and how its last read went. */
export function getConnection(): Promise<Connection> {
  return inTauri ? call<Connection>("connection") : Promise.resolve(mock.connection());
}

/** Find the account, read it and keep it if that works; throws a `Problem`. */
export function connect(address: string, user: string, password: string): Promise<void> {
  return inTauri ? call("connect", { address, user, password }) : mock.connect(address, user, password);
}

/** Forget the account and its password; throws a `Problem`. */
export function disconnect(): Promise<void> {
  return inTauri ? call("disconnect") : Promise.resolve(mock.disconnect());
}

/** Read the account now; `onEventsChanged` tells when it is done. */
export function readAgain(): Promise<void> {
  return inTauri ? call("read_again") : Promise.resolve();
}

/** A day or month is viewed: read its events if that was not done yet; `onEventsChanged` follows. */
export function reach(date: string): Promise<void> {
  return inTauri ? call("reach", { date }) : Promise.resolve();
}

/** The calendars and whether each counts. */
export function getCalendars(): Promise<Calendars> {
  return inTauri ? call<Calendars>("calendars") : Promise.resolve(mock.calendars());
}

export function chooseCalendar(address: string, chosen: boolean): Promise<void> {
  return inTauri ? call("choose_calendar", { address, chosen }) : Promise.resolve(mock.chooseCalendar(address, chosen));
}

/** Show the birthdays of the contacts or not. */
export function chooseBirthdays(shown: boolean): Promise<void> {
  return inTauri ? call("choose_birthdays", { shown }) : Promise.resolve(mock.chooseBirthdays(shown));
}

/** Hide the popover (Esc on the main view). */
export function hidePopover(): Promise<void> {
  return inTauri ? call("hide_popover") : Promise.resolve();
}

/** Called when the events were read anew from the account. */
export async function onEventsChanged(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("events-changed", fn);
}

/** Called when the popover is shown again, to refresh. */
export async function onShown(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("popover-shown", fn);
}
