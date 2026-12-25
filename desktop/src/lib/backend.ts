// The only way the interface reaches the app. In Tauri it calls the commands of src-tauri; in the
// browser preview (`npm run dev`) the mock answers, so the view runs without Tauri.

import type {
  Chip,
  ChipAnswer,
  AbsenceSpan,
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
  FitKind,
  Found,
  FreeTime,
  NotifySettings,
  Offer,
  Outlook,
  People,
  PlaceOffers,
  Room,
  Round,
  Target,
  TimeChange,
  TypeEdit,
  Types,
} from "./types";
import * as mock from "./mock";

const inTauri = "__TAURI_INTERNALS__" in window;

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

/** Non-null if Daylet could not open its local database at startup and edits won't be saved. */
export function getStorageError(): Promise<string | null> {
  return inTauri ? call<string | null>("storage_error") : Promise.resolve(null);
}

/** The view of a day, or of today. */
export function getDay(date?: string): Promise<Day> {
  return inTauri ? call<Day>("day", { date: date ?? null }) : Promise.resolve(mock.day(date));
}

/** The days of the month a date lies in, with their free time. */
export function getMonth(date: string): Promise<DayChoice[]> {
  return inTauri ? call<DayChoice[]>("month", { date }) : Promise.resolve(mock.month(date));
}

/** Whole weeks from the one `start` lies in, for the planner. */
export function getOutlook(start: string, weeks: number): Promise<Outlook> {
  return inTauri ? call<Outlook>("outlook", { start, weeks }) : Promise.resolve(mock.outlook(start, weeks));
}

/** Open the planner window on a day, or bring it to the front. */
export function openPlanner(date: string | null): Promise<void> {
  return inTauri ? call("open_planner", { date }) : Promise.resolve(mock.openPlanner(date));
}

/** Called in the planner when it is asked for again, on another day. */
export async function onPlannerDay(fn: (date: string) => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<string>("planner-day", (e) => fn(e.payload));
}

/** Tick or untick a preparation. */
export function togglePreparation(id: string): Promise<void> {
  return inTauri ? call("toggle_preparation", { id }) : Promise.resolve(mock.toggle(id));
}

/** Resolve a preparation for a day (↑), or take it back (null). */
export function intendPreparation(id: string, date: string | null): Promise<void> {
  return inTauri ? call("intend_preparation", { id, date }) : Promise.resolve(mock.intend(id, date));
}

/** The chip of an event, for its sheet; null if it has none. */
export function getChip(uid: string, date: string): Promise<Chip | null> {
  return inTauri ? call<Chip | null>("event_chip", { uid, date }) : Promise.resolve(mock.chip(uid));
}

/** Whom one can call or write to about an event. */
export function getPeople(uid: string, date: string): Promise<People> {
  return inTauri ? call<People>("chip_people", { uid, date }) : Promise.resolve(mock.people(uid));
}

/** A new mail in the mail program; nothing is sent. */
export function writeMail(address: string): Promise<void> {
  return inTauri ? call("write_mail", { address }) : Promise.resolve(mock.writeMail(address));
}

/** Answer the chip of an event, all at once. */
export function answerChip(uid: string, date: string, answer: ChipAnswer): Promise<void> {
  return inTauri ? call("answer_chip", { uid, date, answer }) : Promise.resolve(mock.answerChip(uid, answer));
}

/** Events, preparations and types that fit; null for less than two letters. */
export function search(query: string): Promise<Found | null> {
  return inTauri ? call<Found | null>("search", { query }) : Promise.resolve(mock.search(query));
}

/** Read the years around for the search; false if a calendar did not answer. */
export function readForSearch(): Promise<boolean> {
  return inTauri ? call<boolean>("search_wide") : Promise.resolve(true);
}

/** Take the last answer to a chip back. */
export function undoChip(): Promise<void> {
  return inTauri ? call("undo_chip") : Promise.resolve(mock.undoChip());
}

/** A freely typed preparation for an event. */
export function addPreparation(uid: string, date: string, title: string, lead: Lead): Promise<void> {
  return inTauri ? call("add_preparation", { uid, date, title, lead }) : Promise.resolve(mock.add(uid, title, lead));
}

/** A preparation for its sheet; null if it is gone. */
export function getPreparation(id: string): Promise<Preparation | null> {
  return inTauri ? call<Preparation | null>("preparation", { id }) : Promise.resolve(mock.preparation(id));
}

/** Another name or lead for one preparation. */
export function changePreparation(id: string, change: { title?: string; lead?: Lead }): Promise<void> {
  return inTauri ? call("change_preparation", { id, change }) : Promise.resolve(mock.changePreparation(id, change));
}

export function removePreparation(id: string): Promise<void> {
  return inTauri ? call("remove_preparation", { id }) : Promise.resolve(mock.removePreparation(id));
}

/** What was removed last comes back (the undo). */
export function restorePreparations(): Promise<void> {
  return inTauri ? call("restore_preparations") : Promise.resolve(mock.restorePreparations());
}

/** Preparations whose event left its day: they go to the one on `to`, or away (null). */
export function settleLost(uid: string, date: string, to: string | null): Promise<void> {
  return inTauri ? call("settle_lost", { uid, date, to }) : Promise.resolve(mock.settleLost());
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

/** Take the last type rename, cue edit, or deletion back. */
export function undoType(): Promise<void> {
  return inTauri ? call("undo_type") : Promise.resolve(mock.undoType());
}

/** Free stretches of at least `length` minutes in `window` over `days` days from `start`. */
export function getFreeTimes(start: string, days: number, window: FitKind, length: number): Promise<FreeTime[]> {
  return inTauri
    ? call<FreeTime[]>("free_times", { start, days, window, length })
    : Promise.resolve(mock.freeTimes(start, days, window, length));
}

/** Open rounds (*Andere fragen*) kept on this device. */
export function getRounds(): Promise<Round[]> {
  return inTauri ? call<Round[]>("rounds") : Promise.resolve(mock.rounds());
}

/** Save a new or updated round (*Andere fragen*). */
export function putRound(round: Round): Promise<Round> {
  return inTauri ? call<Round>("put_round", { round }) : Promise.resolve(mock.putRound(round));
}

/** Record who can make which offered times of a round. */
export function answerRound(id: string, name: string, suits: number[]): Promise<void> {
  return inTauri ? call("answer_round", { id, name, suits }) : Promise.resolve(mock.answerRound(id, name, suits));
}

/** Close a round (*Andere fragen*). */
export function endRound(id: string): Promise<void> {
  return inTauri ? call("end_round", { id }) : Promise.resolve(mock.endRound(id));
}

/** The account and how its last read went. */
export function getConnection(): Promise<Connection> {
  return inTauri ? call<Connection>("connection") : Promise.resolve(mock.connection());
}

/** Find the account, read it and keep it if that works; throws a `Problem`. `address` is an e-mail
 * address, a domain or the server's address; `provider` the one chosen, else the one of the domain. */
export function connect(address: string, user: string, password: string, provider: string | null): Promise<void> {
  return inTauri
    ? call("connect", { address, user, password, provider })
    : mock.connect(address, user, password, provider);
}

/** Popover or sidebar, on this machine. */
export function getWindowForm(): Promise<WindowForm> {
  return inTauri ? call<WindowForm>("window_form") : Promise.resolve(mock.windowForm());
}

/** Keeps popover or sidebar and the edge; an open window changes at once. */
export function setWindowForm(f: WindowForm): Promise<void> {
  return inTauri ? call("set_window_form", { form: f.form, side: f.side }) : Promise.resolve(mock.setWindowForm(f));
}

/** Pinned, it stays when another window gets the focus; the sidebar stays in front. Hiding unpins. */
export function setPinned(pinned: boolean): Promise<void> {
  return inTauri ? call("set_pinned", { pinned }) : Promise.resolve();
}

/** Called when the popover was hidden. */
export async function onHidden(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("popover-hidden", fn);
}

/** The key that shows or hides the popover. */
export function getToggleKey(): Promise<ToggleKey> {
  return inTauri ? call<ToggleKey>("toggle_key") : Promise.resolve(mock.toggleKey());
}

/** A new key (empty: none); throws a `ToggleKeyProblem` if it cannot be held, the old one stays. */
export function setToggleKey(keys: string): Promise<void> {
  return inTauri ? call("set_toggle_key", { keys }) : Promise.resolve(mock.setToggleKey(keys));
}

/** While a key is recorded the global one must not fire: the popover would hide. */
export function suspendToggleKey(suspended: boolean): Promise<void> {
  return inTauri ? call("suspend_toggle_key", { suspended }) : Promise.resolve();
}

/** The known calendar and contacts services, by name. */
export function getProviders(): Promise<Provider[]> {
  return inTauri ? call<Provider[]>("providers") : Promise.resolve(mock.providers());
}

/** The service of an e-mail address or domain, or the one chosen (`id`), with the login name for the
 * typed address. */
export function findProvider(typed: string, id: string | null = null): Promise<Provider | null> {
  return inTauri
    ? call<Provider | null>("find_provider", { typed, id })
    : Promise.resolve(mock.findProvider(typed, id));
}

/** Opens the provider's page for app passwords or its help in the browser. */
export function openProviderLink(id: string, page: "appPassword" | "docs"): Promise<void> {
  return inTauri ? call("open_provider_link", { id, page }) : Promise.resolve(mock.openProviderLink(id, page));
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

/** An occurrence on `date` (at `start`, HH:MM) of an event, with all the sheet shows; null if it is gone. */
export function getEvent(
  calendar: string,
  uid: string,
  date: string,
  start: string | null,
): Promise<EventDetail | null> {
  return inTauri
    ? call<EventDetail | null>("event", { calendar, uid, date, start })
    : Promise.resolve(mock.event(calendar, uid, date, start));
}

/** What was said about an entry (free, away); null if it is no whole day or longer. */
export function getAbsence(uid: string, date: string): Promise<AbsenceSpan | null> {
  return inTauri ? call<AbsenceSpan | null>("absence", { uid, date }) : Promise.resolve(mock.absence(uid));
}

/** Say whether the user is free and away during an entry; null takes the answer back. */
export function answerAbsence(
  uid: string,
  date: string,
  answer: { free: boolean; away: boolean } | null,
): Promise<void> {
  return inTauri
    ? call("answer_absence", { uid, date, answered: !!answer, free: !!answer?.free, away: !!answer?.away })
    : Promise.resolve(mock.answerAbsence(uid, answer));
}

/** Let a calendar rest while the user is free, or not. */
export function pauseCalendar(address: string, paused: boolean): Promise<void> {
  return inTauri ? call("pause_calendar", { address, paused }) : Promise.resolve(mock.pauseCalendar(address, paused));
}

/** The preparations of an occurrence, open and done. */
export function getEventPreparations(uid: string, date: string): Promise<EventPrep[]> {
  return inTauri
    ? call<EventPrep[]>("event_preparations", { uid, date })
    : Promise.resolve(mock.eventPreparations(uid, date));
}

/** The time after one change. */
export function changeTime(draft: EventTime, change: TimeChange): Promise<EventTime> {
  return inTauri ? call<EventTime>("change_draft", { draft, change }) : Promise.resolve(mock.changeTime(draft, change));
}

/** The day an event is placed on, without the occurrence itself (`uid` on `date`). */
export function getRoom(draft: EventTime, uid: string | null, date: string | null): Promise<Room> {
  return inTauri ? call<Room>("room", { draft, uid, date }) : Promise.resolve(mock.room(draft, uid));
}

/** Where a new event on `date` is laid first. */
export function newTime(date: string): Promise<EventTime> {
  return inTauri ? call<EventTime>("new_event", { date }) : Promise.resolve(mock.newTime(date));
}

/** The type that fits a title being typed. */
export function getOffer(title: string): Promise<Offer | null> {
  return inTauri ? call<Offer | null>("offer", { title }) : Promise.resolve(mock.offer(title));
}

/** The calendars a new event can go into. */
export function getTargets(): Promise<Target[]> {
  return inTauri ? call<Target[]>("targets") : Promise.resolve(mock.targets());
}

/** Whether the whole series can take the time `next` instead of `old`. */
export function wholeSeriesPossible(old: EventTime, next: EventTime): Promise<boolean> {
  return inTauri ? call<boolean>("whole_series", { old, new: next }) : Promise.resolve(mock.wholeSeries(old, next));
}

/** *Sichern*: the content over the occurrence, its following occurrences, or its whole series. Throws the reason. */
export function saveEvent(
  calendar: string,
  uid: string,
  date: string,
  start: string | null,
  content: EventContent,
  whole: boolean,
  following = false,
): Promise<void> {
  return inTauri
    ? call("save_event", { calendar, uid, date, start, content, whole, following })
    : mock.saveEvent(uid, date, content, whole);
}

/** A new event in `calendar`, repeating by `rule`; `offer`: with the preparations of its type. Gives its UID. */
export function createEvent(
  calendar: string,
  content: EventContent,
  rule: string | null,
  offer: boolean,
): Promise<string> {
  return inTauri
    ? call<string>("create_event", { calendar, content, rule, offer })
    : mock.createEvent(calendar, content, rule, offer);
}

/** Delete the occurrence, its following occurrences, or its whole series. */
export function deleteEvent(
  calendar: string,
  uid: string,
  date: string,
  start: string | null,
  whole: boolean,
  following = false,
): Promise<void> {
  return inTauri
    ? call("delete_event", { calendar, uid, date, start, whole, following })
    : mock.deleteEvent(uid, date, whole);
}

/** Take the last change of an event back. */
export function undoEvent(): Promise<void> {
  return inTauri ? call("undo_event") : mock.undoEvent();
}

/** The reminders: on this machine, and the general times for all devices. */
export function getNotifySettings(): Promise<NotifySettings> {
  return inTauri ? call<NotifySettings>("notify_settings") : Promise.resolve(mock.notifySettings());
}

/** The general times of the reminders, for all devices (`enabled` is not looked at). */
export function setNotifySettings(settings: NotifySettings): Promise<void> {
  return inTauri ? call("set_notify_settings", { settings }) : Promise.resolve(mock.setNotifySettings(settings));
}

/** Reminders on this machine on or off. */
export function notifyHere(on: boolean): Promise<void> {
  return inTauri ? call("notify_here", { on }) : Promise.resolve(mock.notifyHere(on));
}

/** Whether to ask once, after connecting, if Daylet should remind and start at login. */
export function getStartQuestion(): Promise<boolean> {
  return inTauri ? call<boolean>("start_question") : Promise.resolve(mock.startQuestion());
}

export function answerStart(remind: boolean, atLogin: boolean): Promise<void> {
  return inTauri ? call("answer_start", { remind, atLogin }) : Promise.resolve(mock.answerStart(remind, atLogin));
}

/** The code that sets up the phone, as SVG; it holds the password. Throws a `Problem`. */
export function pairingCode(): Promise<string> {
  return inTauri ? call<string>("pairing_code") : Promise.resolve(mock.pairingCode());
}

/** *Testmeldung senden*. */
export function notifyTest(): Promise<void> {
  return inTauri ? call("notify_test") : Promise.resolve();
}

/** Whether Daylet starts at login. */
export function getAutostart(): Promise<boolean> {
  return inTauri ? call<boolean>("autostart") : Promise.resolve(mock.autostart());
}

export function setAutostart(on: boolean): Promise<void> {
  return inTauri ? call("set_autostart", { on }) : Promise.resolve(mock.setAutostart(on));
}

/** A click on a reminder: its day, with the event in view. */
export async function onOpenDay(fn: (date: string, uid: string) => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen<{ date: string; uid: string }>("open-day", (e) => fn(e.payload.date, e.payload.uid));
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

/** Called when Daylet's own data were synced and nothing changed here (else `onEventsChanged`). */
export async function onSynced(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("synced", fn);
}

/** Called when the popover is shown again, to refresh. */
export async function onShown(fn: () => void): Promise<void> {
  if (!inTauri) return;
  const { listen } = await import("@tauri-apps/api/event");
  await listen("popover-shown", fn);
}

/** Where an event called `title` could be; null for no idea. The first call reads the account (two years). */
export function getPlaceOffers(title: string): Promise<PlaceOffers | null> {
  return inTauri ? call<PlaceOffers | null>("place_offers", { title }) : Promise.resolve(mock.placeOffers(title));
}

/** A link in the place in the browser, any other place on the map. */
export function openPlace(place: string): Promise<void> {
  return inTauri ? call("open_place", { place }) : Promise.resolve(mock.openPlace(place));
}

/** The place holds a web link (a video call): *Öffnen* instead of *Route*. */
export function placeIsLink(place: string): boolean {
  return /https?:\/\//.test(place);
}

/** Spex, the AI of the Spexlets, is set up. The preview pretends it is. */
export function spexReady(): Promise<boolean> {
  return inTauri ? call<boolean>("spex_ready") : Promise.resolve(true);
}

/** Open Spex on an event (its id as in `daylet mcp`) or a day. */
export function spexAbout(kind: "event" | "day", id: string, title: string): Promise<void> {
  return inTauri ? call("spex_about", { kind, id, title }) : Promise.resolve();
}

export interface DiagnosticsInfo {
  version: string;
  package: string;
  data_dir: string;
  tray_available: boolean;
}

export function getDiagnosticsInfo(): Promise<DiagnosticsInfo> {
  return inTauri
    ? call<DiagnosticsInfo>("diagnostics_info")
    : Promise.resolve({
        version: "0.5.0",
        package: "preview",
        data_dir: "~/.local/share/daylet",
        tray_available: true,
      });
}

export function getDiagnosticsReport(): Promise<string> {
  return inTauri ? call<string>("diagnostics_report") : Promise.resolve("Daylet 0.5.0 (preview)\n");
}

export function openDataDir(): Promise<void> {
  return inTauri ? call("open_data_dir") : Promise.resolve();
}

export function openIssueTracker(): Promise<void> {
  return inTauri ? call("open_issue_tracker") : Promise.resolve();
}
