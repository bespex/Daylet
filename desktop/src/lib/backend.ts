// The only way the interface reaches the app. In Tauri it calls the commands of src-tauri; in the
// browser preview (`npm run dev`) the mock answers, so the view runs without Tauri.

import type { Day } from "./types";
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

/** Tick or untick a preparation. */
export function togglePreparation(id: string): Promise<void> {
  return inTauri ? call("toggle_preparation", { id }) : Promise.resolve(mock.toggle(id));
}

/** Resolve a preparation for a day (↑), or take it back (null). */
export function intendPreparation(id: string, date: string | null): Promise<void> {
  return inTauri ? call("intend_preparation", { id, date }) : Promise.resolve(mock.intend(id, date));
}

/** Hide the popover (Esc on the main view). */
export function hidePopover(): Promise<void> {
  return inTauri ? call("hide_popover") : Promise.resolve();
}

/** Called when the popover is shown again, to refresh. */
export async function onShown(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("popover-shown", fn);
}
