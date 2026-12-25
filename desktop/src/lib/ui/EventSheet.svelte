<script lang="ts" module>
  import type { EventContent } from "../types";

  /** The steps of the sheet. */
  export type SheetStep = "view" | "move" | "edit" | "new" | "which" | "guests" | "where";

  /** Where the sheet of an event begins: a step, or deleting it at once (the context menu). */
  export type SheetStart = "view" | "move" | "edit" | "delete";

  /** What was on a sheet closed with changes, to bring it back. */
  export interface SheetResume {
    next: EventContent;
    step: SheetStep;
    rule: string | null;
    target: string | null;
    offerTaken: boolean;
    said: { free: boolean; away: boolean };
    /** The month is open: the day is still to be chosen. */
    pickDay?: boolean;
  }
</script>

<script lang="ts">
  // The sheet of an event, as on the phone (EventSheet.kt, benutzerfuehrung.md §3–§9): a click shows
  // it and changes nothing; *Verschieben* and *Bearbeiten* are steps of their own; nothing is written
  // before *Sichern*, always at the lower right. A series asks once what is meant, a deletion with
  // guests asks first, a new event asks once for its calendar.
  //
  // On the desktop it is a card over the popover, as wide and high as it needs: times are typed or
  // turned with ↑/↓ and the wheel, the day comes from the month under its button, the event is pushed
  // along the sun with the mouse. Keys: V verschieben, B bearbeiten, Entf löschen, Strg+Enter sichern,
  // Esc one step back.
  import { onMount, tick } from "svelte";
  import {
    addPreparation,
    answerAbsence,
    changeTime,
    createEvent,
    deleteEvent,
    getAbsence,
    getChip,
    getEvent,
    getEventPreparations,
    getNotifySettings,
    getOffer,
    getPlaceOffers,
    getRoom,
    getTargets,
    newTime,
    openPlace,
    placeIsLink,
    reach,
    saveEvent,
    togglePreparation,
    undoEvent,
    wholeSeriesPossible,
  } from "../backend";
  import type {
    Chip,
    NotifySettings,
    EventDetail,
    EventPrep,
    EventTime,
    Lead,
    Offer,
    PlaceOffers,
    Room,
    Target,
    TimeChange,
  } from "../types";
  import {
    argb,
    before,
    beforeDay,
    dayAndMonth,
    dayOfMonth,
    fit,
    leadLabel,
    length,
    longDay,
    noticeDay,
    placeSource,
    repeats,
    rule as ruleName,
    spokenDay,
    when,
    wholeSeries,
    weekday,
    whichDay,
  } from "../words";
  import type { EventRef } from "./DayList.svelte";
  import AbsenceToggles from "./AbsenceToggles.svelte";
  import type { Desk } from "../desk.svelte";
  import EventChip from "./EventChip.svelte";
  import LeadChips from "./LeadChips.svelte";
  import MonthPicker from "./MonthPicker.svelte";
  import PlaceBar from "./PlaceBar.svelte";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";
  import PrepRow from "./PrepRow.svelte";
  import SpexButton from "./SpexButton.svelte";
  import TimeField from "./TimeField.svelte";

  let {
    event: ref,
    newOn,
    newAt = null,
    first = "view",
    resume,
    today,
    onclose,
    ondone,
    onshow,
    onchanged,
    onprep,
    desk,
  }: {
    /** The event to show; missing for a new one. */
    event?: EventRef;
    /** A new event on that day. */
    newOn?: string;
    /** … beginning then (HH:MM), else where the core lays it. */
    newAt?: string | null;
    first?: SheetStart;
    resume?: SheetResume;
    today: string;
    /** Closed; with what was on it if it would be lost. */
    onclose: (lost: { text: string; resume: SheetResume } | null) => void;
    /** Written: what to say and how to take it back. */
    ondone: (text: string, undo: () => Promise<void>) => void;
    /** The day the event is on now comes into view. */
    onshow: (date: string) => void;
    /** Preparations changed: the day behind is read again. */
    onchanged: () => void;
    /** Show a preparation, over this sheet. */
    onprep: (id: string) => void;
    /** The desk it lies on: what its chip does, and when something was changed there. */
    desk: Desk;
  } = $props();

  const TIMED: (number | null)[] = [null, 0, 5, 10, 15, 30, 60, 120, 1440];
  const ALL_DAY: (number | null)[] = [null, 360, 900, 6 * 1440 + 900];
  const RULES: (string | null)[] = [null, "FREQ=DAILY", "FREQ=WEEKLY", "FREQ=MONTHLY", "FREQ=YEARLY"];
  const LENGTHS: [number, string][] = [
    [15, "15 Min"],
    [30, "30 Min"],
    [60, "1 Std"],
    [120, "2 Std"],
    [180, "3 Std"],
  ];
  const LAST_TARGET = "daylet.calendar";

  let loaded = $state(false);
  let detail = $state<EventDetail | null>(null);
  /** As it is in the calendar; for a new one, as it was laid first. */
  // svelte-ignore state_referenced_locally
  let content = $state<EventContent>(empty(today));
  /** What was changed so far. */
  // svelte-ignore state_referenced_locally
  let next = $state<EventContent>(empty(today));
  let way = $state<SheetStep[]>([]);
  const step = $derived(way[way.length - 1] ?? "view");
  let problem = $state<string | null>(null);
  let busy = $state(false);
  let deleting = $state(false);
  let preps = $state<EventPrep[]>([]);
  let adding = $state(false);
  let prepTitle = $state("");
  let prepLead = $state<Lead>("sameDay");
  let room = $state<Room | null>(null);
  let wholeOk = $state(false);
  let picking = $state<"first" | "last" | null>(null);
  // a new one only
  let rule = $state<string | null>(null);
  let target = $state<string | null>(null);
  let targets = $state<Target[]>([]);
  /** The general reminders, to say what "wie üblich" is. */
  let usual = $state<NotifySettings | null>(null);
  let offer = $state<Offer | null>(null);
  let offerTaken = $state(false);

  /** Free, away? For a whole day or longer: what was said, or for a new one what is chosen. */
  let said = $state({ free: false, away: false });
  let placeable = $state(false);
  let chip = $state<Chip | null>(null);

  async function loadChip(): Promise<void> {
    if (ref) chip = await getChip(ref.uid, ref.date);
  }

  async function say(free: boolean, away: boolean): Promise<void> {
    if (!ref) return;
    try {
      await answerAbsence(ref.uid, ref.date, { free, away });
      said = { free, away };
      onchanged();
    } catch (e) {
      problem = String(e);
    }
  }

  let card: HTMLElement;

  function empty(date: string): EventContent {
    return {
      title: "",
      time: { first: date, last: date, from: "09:00", until: "10:00", allDay: true, minutes: 0 },
      place: "",
      notes: "",
      reminders: [],
    };
  }

  const fresh = $derived(!ref);
  const changed = $derived(JSON.stringify(next) !== JSON.stringify(content));
  /** Title, time and place are the user's to change. */
  const own = $derived(fresh || (!!detail && detail.writable && !detail.invitedBy));
  /** This occurrence alone can become what is on the sheet. */
  const mayOne = $derived(!!detail && (!detail.series || detail.singleFree));
  /** So can the whole series. */
  const mayAll = $derived(!!detail && detail.series && wholeOk);
  const mayDay = $derived(fresh || (own && mayOne));
  const mayTime = $derived(mayDay || (own && !!detail?.seriesTimeFree));
  const t = $derived(next.time);
  const start = $derived(ref?.slot?.start ?? null);
  /** A new event long enough to ask whether one is free or away. */
  const asks = $derived(fresh && (t.allDay || t.minutes >= 24 * 60));

  onMount(() => {
    void open();
  });

  async function open(): Promise<void> {
    try {
      if (ref) {
        detail = ref.calendar ? await getEvent(ref.calendar, ref.uid, ref.date, start) : null;
        content = detail ? detail.content : lite(ref);
        void loadPreps();
        await loadChip();
        const a = await getAbsence(ref.uid, ref.date);
        placeable = !!a;
        if (a) said = { free: a.free, away: a.away };
      } else {
        let time = await newTime(newOn ?? today);
        if (newAt) time = await changeTime(time, { kind: "from", time: newAt });
        content = { ...empty(time.first), time };
      }
    } catch (e) {
      problem = String(e);
      content = ref ? lite(ref) : empty(newOn ?? today);
    }
    next = structuredClone($state.snapshot(content));
    let go: SheetStep = !ref ? "new" : first === "delete" ? "view" : first;
    if (go === "move" && !mayTime) go = "view";
    if (go === "edit" && !detail?.writable) go = "view";
    way = go === "view" || go === "new" ? [go] : ["view", go];
    if (resume) {
      next = resume.next;
      rule = resume.rule;
      target = resume.target;
      offerTaken = resume.offerTaken;
      if (fresh) said = resume.said;
      way = resume.step === "view" || resume.step === "new" ? [resume.step] : [way[0], resume.step];
    }
    loaded = true;
    if (first === "delete" && !resume && own && detail) remove();
    await tick();
    card?.querySelector<HTMLElement>("[data-first]")?.focus();
    if (!resume?.pickDay) return;
    const day = card?.querySelector<HTMLElement>("[data-month-opener]");
    if (day) pick("first", day);
  }

  /** A birthday from the contacts or an event of the example: only its preparations. */
  function lite(r: EventRef): EventContent {
    const c = empty(r.date);
    c.title = r.title;
    if (r.slot) c.time = { ...c.time, from: r.slot.start, until: r.slot.end, allDay: false };
    return c;
  }

  $effect(() => {
    if (!desk.changes) return;
    void loadPreps();
    void loadChip();
  });

  async function loadPreps(): Promise<void> {
    if (!ref) return;
    preps = await getEventPreparations(ref.uid, ref.date);
  }

  function go(s: SheetStep): void {
    problem = null;
    picking = null;
    way = [...way, s];
    if (s === "edit" && fresh) void loadTargets();
    if (s === "edit" && !usual)
      void getNotifySettings().then(
        (n) => (usual = n),
        () => {},
      );
    void tick().then(() => card?.querySelector<HTMLElement>("[data-first]")?.focus());
  }

  /** One level back; *Abbrechen* leaves the event as it was. */
  function back(): void {
    problem = null;
    picking = null;
    if (way.length <= 1) return close();
    way = way.slice(0, -1);
    if (step === "view") next = structuredClone($state.snapshot(content));
    deleting = false;
  }

  function close(): void {
    const lost = fresh ? next.title.trim() !== "" : changed;
    onclose(
      lost
        ? {
            text: fresh ? "Termin nicht angelegt." : "Änderungen nicht gesichert.",
            resume: { next: $state.snapshot(next), step, rule, target, offerTaken, said: $state.snapshot(said) },
          }
        : null,
    );
  }

  // ---- time --------------------------------------------------------------------------------------

  let version = 0;
  /** The last change on its way to the core: *Sichern* waits for it. */
  let pending: Promise<void> = Promise.resolve();
  function change(c: TimeChange): Promise<void> {
    pending = changeNow(c);
    return pending;
  }

  async function changeNow(c: TimeChange): Promise<void> {
    const v = ++version;
    try {
      const time = await changeTime($state.snapshot(next.time), c);
      if (v !== version) return;
      // a reminder chosen for a time means something else for a whole day
      const reminders =
        time.allDay === next.time.allDay
          ? next.reminders
          : time.allDay === content.time.allDay
            ? content.reminders
            : [];
      next = { ...next, time, reminders };
      if (time.first !== content.time.first) void reach(time.first);
    } catch (e) {
      problem = String(e);
    }
  }

  // the day it is placed on, and whether the whole series can follow
  $effect(() => {
    const time = $state.snapshot(next.time) as EventTime;
    if (!loaded || (step !== "move" && step !== "new" && step !== "edit")) return;
    void getRoom(time, detail?.uid ?? null, detail ? (ref?.date ?? null) : null).then((r) => {
      if (JSON.stringify(time) === JSON.stringify(next.time)) room = r;
    });
  });
  $effect(() => {
    const time = $state.snapshot(next.time) as EventTime;
    if (!detail?.series) return;
    void wholeSeriesPossible($state.snapshot(content.time) as EventTime, time).then((ok) => (wholeOk = ok));
  });
  // where it could be, while it has no place: from the title, as on the phone
  let places = $state<PlaceOffers | null>(null);
  let placeMenu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  let placesTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const title = next.title;
    if (!loaded || !own || next.place.trim()) return;
    clearTimeout(placesTimer);
    placesTimer = setTimeout(async () => {
      try {
        const found = await getPlaceOffers(title);
        if (title === next.title) places = found;
      } catch {
        places = null;
      }
    }, 300);
  });

  /** A place taken from the offers; on the sheet as it is, it is written with *Sichern* after *Bearbeiten*. */
  function takePlace(place: string): void {
    if (step === "view") go("edit");
    next = { ...next, place };
  }

  function choosePlace(e: MouseEvent): void {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    placeMenu = {
      x: r.left,
      y: r.bottom + 4,
      items: (places?.offers ?? []).map((o) => ({
        label: o.place,
        keys: o.contact ?? "früher",
        act: () => takePlace(o.place),
      })),
    };
  }

  // the type that fits a title being typed
  let offerTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const title = next.title;
    if (!fresh) return;
    clearTimeout(offerTimer);
    offerTimer = setTimeout(async () => {
      const o = title.trim() ? await getOffer(title) : null;
      if (offerTaken && o?.name !== offer?.name) offerTaken = false;
      offer = o;
    }, 250);
  });

  /** The time now; on another day than the app's today (the preview) the day has not begun. */
  function nowClock(): string {
    const d = new Date();
    const iso = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
    if (iso !== today) return "00:00";
    return `${String(d.getHours()).padStart(2, "0")}:${String(d.getMinutes()).padStart(2, "0")}`;
  }

  // ---- preparations ------------------------------------------------------------------------------

  async function toggle(id: string): Promise<void> {
    problem = null;
    try {
      await togglePreparation(id);
      await loadPreps();
      onchanged();
    } catch (e) {
      problem = String(e);
    }
  }

  async function addPrep(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const title = prepTitle.trim();
    if (!ref || !title) return;
    problem = null;
    try {
      await addPreparation(ref.uid, ref.date, title, prepLead);
      prepTitle = "";
      prepLead = "sameDay";
      await loadPreps();
      onchanged();
    } catch (err) {
      problem = String(err);
    }
  }

  // ---- writing -----------------------------------------------------------------------------------

  async function writing(work: () => Promise<void>): Promise<void> {
    if (busy) return;
    busy = true;
    problem = null;
    try {
      await work();
    } catch (e) {
      problem = String(e);
    } finally {
      busy = false;
    }
  }

  /** *Sichern*: a series asks what is meant (this one, this and following, or whole series). */
  async function save(): Promise<void> {
    await pending;
    if (busy || !next.title.trim()) return;
    if (fresh) return create();
    if (!detail) return;
    if (!changed) return back();
    if (detail.series) {
      deleting = false;
      go("which");
    } else void store(false, false);
  }

  function store(whole: boolean, following = false): Promise<void> {
    return writing(async () => {
      const d = detail!;
      const old = ref!.date;
      await saveEvent(d.calendar, d.uid, old, start, $state.snapshot(next), whole, following);
      const time = next.time;
      const same =
        time.allDay === content.time.allDay &&
        time.first === content.time.first &&
        time.last === content.time.last &&
        (time.allDay || (time.from === content.time.from && time.until === content.time.until));
      const text = same
        ? "Gesichert"
        : following
          ? `Ab ${dayAndMonth(time.first, today)} geändert`
          : whole
            ? `${wholeSeries(d.repeat ?? "", old)} geändert`
            : `Verschoben auf ${dayAndMonth(time.first, today)}${time.allDay ? "" : `, ${time.from}`}`;
      onshow(whole ? old : time.first);
      ondone(text, undoEvent);
    });
  }

  async function loadTargets(): Promise<void> {
    targets = await getTargets();
  }

  /** The calendar for a new event: chosen here, else the last used, else the only one. */
  const chosenTarget = $derived(
    targets.find((c) => c.address === target) ??
      targets.find((c) => c.address === localStorage.getItem(LAST_TARGET)) ??
      (targets.length === 1 ? targets[0] : null),
  );

  function create(): Promise<void> {
    return writing(async () => {
      if (targets.length === 0) await loadTargets();
      if (targets.length === 0) throw "Kein Kalender nimmt Termine an.";
      const into = chosenTarget;
      if (!into) return go("where");
      const content = $state.snapshot(next);
      content.title = content.title.trim();
      const uid = await createEvent(into.address, content, rule, offerTaken);
      // the event exists by now: a failure here must not keep the sheet open, or it is made twice
      let kept = true;
      if (asks && (said.free || said.away))
        await answerAbsence(uid, content.time.first, $state.snapshot(said)).catch(() => (kept = false));
      localStorage.setItem(LAST_TARGET, into.address);
      onshow(content.time.first);
      ondone(`${content.title} angelegt${kept ? "" : ", „frei“ und „weg“ nicht gesichert"}`, undoEvent);
    });
  }

  /** *Termin löschen*: guests may hear of it, a series asks which. Else it goes, with a way back. */
  function remove(): void {
    if (!detail) return;
    deleting = true;
    if (detail.guests > 0 && step !== "guests") go("guests");
    else if (detail.series) go("which");
    else void drop(false);
  }

  function drop(whole: boolean, following = false): Promise<void> {
    return writing(async () => {
      const d = detail!;
      const date = ref!.date;
      await deleteEvent(d.calendar, d.uid, date, start, whole, following);
      const text = following
        ? `${content.title} ab ${dayAndMonth(content.time.first, today)} gelöscht`
        : whole
          ? `${wholeSeries(d.repeat ?? "", content.time.first)} gelöscht`
          : d.series
            ? `${content.title} am ${dayAndMonth(content.time.first, today)} gelöscht`
            : `${content.title} gelöscht`;
      ondone(text, undoEvent);
    });
  }

  // ---- keys --------------------------------------------------------------------------------------

  function typing(e: KeyboardEvent): boolean {
    const el = e.target as HTMLElement | null;
    return !!el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.tagName === "SELECT");
  }

  function onkeydown(e: KeyboardEvent): void {
    if (e.defaultPrevented) return;
    if (e.key === "Escape") {
      e.preventDefault();
      if (picking) picking = null;
      else back();
      return;
    }
    // Enter saves from a line (not from the notes, nor from a time: there it takes the time); Strg+Enter from anywhere
    const editing = step === "move" || step === "edit" || step === "new";
    const el = e.target as HTMLElement;
    const line =
      el.tagName === "INPUT" && !el.classList.contains("time") && (el as HTMLInputElement).type !== "checkbox";
    if (editing && e.key === "Enter" && (e.ctrlKey || line || !typing(e))) {
      if (!e.ctrlKey && !line && el.tagName !== "BODY" && el.tagName !== "DIV") return;
      e.preventDefault();
      save();
      return;
    }
    if (typing(e) || e.ctrlKey || e.altKey || e.metaKey || step !== "view") return;
    const own_ = detail?.writable && own;
    if (e.key === "v" && own_ && mayTime) go("move");
    else if ((e.key === "b" || e.key === "e") && detail?.writable) go("edit");
    else if (e.key === "Delete" && own_) remove();
    else if (e.key === "+" && ref) adding = true;
    else return;
    e.preventDefault();
  }

  /** Where the month opens: under the day button, inside the card. */
  let pickAt = $state({ top: 0, left: 0, height: 0 });

  function pick(which: "first" | "last", button: HTMLElement): void {
    if (picking === which) {
      picking = null;
      return;
    }
    const b = button.getBoundingClientRect();
    const c = card.getBoundingClientRect();
    const half = 172;
    pickAt = {
      top: b.top - c.top,
      height: b.height,
      left: Math.min(Math.max(b.left - c.left + b.width / 2, half - 12), c.width - half + 12),
    };
    picking = which;
  }

  function reminderName(m: number | null): string {
    if (m === null) {
      if (!usual) return "wie üblich";
      const r = t.allDay ? usual.allDay : null;
      const said = r ? (r.on === "never" ? "nie" : `${noticeDay(r.on)}, ${r.at}`) : before(usual.timed);
      return `wie üblich (${said})`;
    }
    return t.allDay ? beforeDay(m) : before(m);
  }

  const scope = $derived.by(() => {
    if (!detail || !changed) return "";
    const day = content.time.first;
    const parts: string[] = [];
    if (detail.series && !(mayOne && mayAll)) {
      if (mayOne) parts.push(`Ändert nur ${longDay(day, today)}.`);
      else {
        const all = wholeSeries(detail.repeat ?? "", day);
        parts.push(`Ändert ${all.charAt(0).toLowerCase()}${all.slice(1)}.`);
      }
    }
    if (detail.guests > 0 && own) parts.push("Die Gäste können davon erfahren.");
    return parts.join(" ");
  });

  const guestText = $derived(detail?.guests === 1 ? "einem Gast" : `${detail?.guests ?? 0} Gästen`);
</script>

<svelte:window {onkeydown} />

{#snippet dayButton(which: "first" | "last", date: string, label: string)}
  <button
    class="value"
    class:on={picking === which}
    data-month-opener
    disabled={!mayDay || busy}
    title={`${label}: Tag wählen`}
    onclick={(e) => pick(which, e.currentTarget)}
  >
    {dayAndMonth(date, today)}
    {#if mayDay}<svg class="arrow" viewBox="0 0 12 8" aria-hidden="true"><path d="M2 2l4 4 4-4" /></svg>{/if}
  </button>
{/snippet}

{#snippet placing(short: boolean)}
  <div class="placing">
    {@render dayButton("first", t.first, "Tag")}
    {#if t.allDay}
      {#if fresh || t.last !== t.first}<span class="dash">–</span>{@render dayButton(
          "last",
          t.last,
          "Letzter Tag",
        )}{/if}
      <span class="quiet-text">ganztägig</span>
    {:else}
      <span class="clock">
        <TimeField
          value={t.from}
          label="Beginn"
          disabled={!mayTime || busy}
          onpick={(v) => change({ kind: "from", time: v })}
        />
        <span class="dash">–</span>
        <TimeField
          value={t.until}
          label="Ende"
          disabled={!mayTime || busy}
          onpick={(v) => change({ kind: "until", time: v })}
        />
        {#if t.minutes > 0}<span class="quiet-text">{length(t.minutes)}</span>{/if}
      </span>
    {/if}
  </div>
  {#if !short && room}
    {#if mayDay}
      <div
        class="week-row"
        onwheel={(e) => {
          e.preventDefault();
          if (Math.abs(e.deltaY) > 2) void change({ kind: "shiftDay", days: e.deltaY > 0 ? 7 : -7 });
        }}
      >
        <button
          class="turn"
          aria-label="Vorige Woche"
          title="Vorige Woche"
          onclick={() => change({ kind: "shiftDay", days: -7 })}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
        </button>
        {#each room.week as d (d.date)}
          <button
            class="cell"
            class:selected={d.date === t.first}
            class:today={d.date === today}
            class:past={d.date < today}
            title={longDay(d.date, today)}
            onclick={() => change({ kind: "day", date: d.date })}
          >
            <span class="wd">{weekday(d.date)}</span>
            <span class="num">{dayOfMonth(d.date)}</span>
            <span class="line">
              <span class="sun" style:width={`${Math.min(100, Math.max(25, d.freePercent))}%`}></span>
            </span>
          </button>
        {/each}
        <button
          class="turn"
          aria-label="Nächste Woche"
          title="Nächste Woche"
          onclick={() => change({ kind: "shiftDay", days: 7 })}
        >
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
        </button>
      </div>
    {/if}
    {#if !t.allDay && t.minutes >= 0 && t.minutes < 24 * 60 && mayTime}
      <PlaceBar {room} time={t} onfrom={(v) => change({ kind: "from", time: v })} />
    {/if}
    <p class="fit">{fit(t, room.clashes, today, nowClock())}</p>
  {/if}
{/snippet}

{#snippet placeIdea(icon: boolean)}
  {#if places && places.offers.length > 0 && !next.place.trim()}
    {@const first = places.offers[0]}
    {@const more = places.offers.length - 1}
    <div class="marked idea">
      {#if icon}
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
          <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11z" /><circle cx="12" cy="10" r="2" />
        </svg>
      {:else}
        <span class="icon"></span>
      {/if}
      <div class="grow">
        <div class="quiet-ink">{places.sure ? `${first.place}?` : "Welcher Ort?"}</div>
        <small>
          {places.sure
            ? placeSource(first.contact) + (more > 0 ? ` · ${more} weitere` : "")
            : `${places.offers.length} Orte passen zum Titel`}
        </small>
      </div>
      {#if places.sure}
        <button class="quiet accent" title={`Ort dazu: ${first.place}`} onclick={() => takePlace(first.place)}>
          Dazu
        </button>
      {/if}
      {#if !places.sure || more > 0}
        <button class="quiet" class:accent={!places.sure} onclick={choosePlace}>Wählen</button>
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet foot()}
  <div class="foot">
    <button class="btn" onclick={back} disabled={busy}>{fresh && way.length > 1 ? "Zurück" : "Abbrechen"}</button>
    <button
      class="btn filled"
      onclick={save}
      disabled={busy || !next.title.trim() || (!fresh && !changed)}
      title="Sichern (Strg+Enter)"
    >
      {busy ? "Sichert …" : "Sichern"}
    </button>
  </div>
{/snippet}

{#if placeMenu}
  <ContextMenu x={placeMenu.x} y={placeMenu.y} items={placeMenu.items} onclose={() => (placeMenu = null)} />
{/if}

<div
  class="backdrop"
  role="presentation"
  onpointerdown={(e) => {
    if (e.target === e.currentTarget) close();
  }}
>
  <div class="card" role="dialog" aria-modal="true" aria-label={next.title || "Neuer Termin"} bind:this={card}>
    <button class="x" aria-label="Schließen" title="Schließen (Esc)" onclick={close}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
    </button>
    {#if ref && loaded && step === "view"}
      <div class="glasses">
        <SpexButton
          kind="event"
          id={`${ref.date}|${start ?? "-"}|${ref.uid}`}
          title={`${content.title}, ${dayAndMonth(ref.date, today)}${start ? `, ${start}` : ""}`}
        />
      </div>
    {/if}
    {#if picking}
      {@const which = picking}
      <div
        class="month-at"
        style:top={`${pickAt.top}px`}
        style:left={`${pickAt.left}px`}
        style:height={`${pickAt.height}px`}
      >
        <MonthPicker
          chosen={which === "first" ? t.first : t.last}
          {today}
          onpick={(d) => {
            picking = null;
            void change(which === "first" ? { kind: "day", date: d } : { kind: "lastDay", date: d });
          }}
          onclose={() => (picking = null)}
        />
      </div>
    {/if}
    {#if !loaded}
      <p class="quiet-text">Lädt …</p>
    {:else if step === "view"}
      <div class="body">
        <h2 class="title">{content.title}</h2>
        <div class="marked">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <circle cx="12" cy="12" r="8" /><path d="M12 8v4l3 2" />
          </svg>
          <div>
            <div>{detail || ref?.slot ? when(content.time, today) : spokenDay(content.time.first, today)}</div>
            <small>
              {[
                whichDay(content.time.first, today),
                !content.time.allDay && content.time.minutes > 0 ? length(content.time.minutes) : null,
                detail?.repeat ? repeats(detail.repeat, content.time.first) : null,
              ]
                .filter(Boolean)
                .join(" · ")}
            </small>
            {#if detail?.invitedBy}<small>Eingeladen von {detail.invitedBy}</small>{/if}
          </div>
        </div>
        {#if content.place.trim()}
          <div class="marked">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11z" /><circle cx="12" cy="10" r="2" />
            </svg>
            <div class="grow selectable">{content.place}</div>
            <button
              class="quiet accent"
              onclick={() =>
                openPlace(content.place).catch((e) => {
                  problem = String(e);
                })}
            >
              {placeIsLink(content.place) ? "Öffnen" : "Route"}
            </button>
          </div>
        {:else if own}
          {@render placeIdea(true)}
        {/if}
        {#if content.notes.trim()}
          <div class="marked">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 4h12v16H6zM9 9h6M9 13h6M9 17h3" />
            </svg>
            <div class="notes selectable">{content.notes.trim()}</div>
          </div>
        {/if}
        {#if detail?.guests}
          <div class="marked">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="9" cy="9" r="3" /><path d="M3 19c0-3 3-5 6-5s6 2 6 5M16 7a3 3 0 0 1 0 6M18 14c2 1 3 3 3 5" />
            </svg>
            <div>{detail.guests === 1 ? "1 Gast" : `${detail.guests} Gäste`}</div>
          </div>
        {/if}
        {#if chip}
          <div class="marked absence"><EventChip {chip} {today} {desk} /></div>
        {/if}
        {#if placeable && !chip?.span}
          <div class="marked absence">
            <AbsenceToggles free={said.free} away={said.away} onchange={(f, a) => void say(f, a)} />
          </div>
        {/if}
        <hr />
        {#each preps as p (p.id)}
          <PrepRow
            title={p.title}
            done={p.done}
            note={p.done || p.lead === "sameDay" ? "" : leadLabel(p.lead)}
            box={34}
            ontoggle={() => toggle(p.id)}
            onopen={() => onprep(p.id)}
          />
        {/each}
        {#if adding}
          <form class="add" onsubmit={addPrep}>
            <!-- svelte-ignore a11y_autofocus -->
            <input
              bind:value={prepTitle}
              placeholder="Vorbereitung"
              aria-label="Neue Vorbereitung"
              autofocus
              onkeydown={(e) => {
                if (e.key === "Escape") {
                  e.preventDefault();
                  e.stopPropagation();
                  adding = false;
                  prepTitle = "";
                }
              }}
              onblur={() => !prepTitle.trim() && (adding = false)}
            />
            {#if ref && ref.date > today}
              <div class="leads"><LeadChips lead={prepLead} onpick={(l) => (prepLead = l)} /></div>
            {/if}
          </form>
        {:else}
          <button class="add-row" title="Vorbereitung hinzufügen (+)" onclick={() => (adding = true)}>
            <span class="plus">+</span>Vorbereitung
          </button>
        {/if}
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      {#if detail?.writable}
        <div class="foot">
          {#if !own}
            <button class="btn" data-first onclick={() => go("edit")}>Erinnerung ändern</button>
          {:else}
            {#if mayTime}<button class="btn" title="Verschieben (V)" onclick={() => go("move")}>
                Verschieben
              </button>{/if}
            <button class="btn" data-first title="Bearbeiten (B)" onclick={() => go("edit")}>Bearbeiten</button>
          {/if}
        </div>
      {:else if detail && !detail.writable}
        <p class="quiet-text note">Dieser Kalender lässt sich nicht ändern.</p>
      {/if}
    {:else if step === "move"}
      <div class="body">
        <h2 class="title">{content.title} verschieben</h2>
        {@render placing(false)}
        {#if scope}<p class="scope">{scope}</p>{/if}
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      {@render foot()}
    {:else if step === "new"}
      <div class="body">
        <input
          class="title-field"
          data-first
          bind:value={next.title}
          placeholder="Was hast du vor?"
          aria-label="Titel"
        />
        {#if offer}
          <div class="offer">
            <span class="grow">
              {offerTaken ? "Mit Vorbereitung" : "Vorher"}: {offer.preparations.map((p) => p.title).join(", ")}
            </span>
            {#if offerTaken}
              <button class="quiet" onclick={() => (offerTaken = false)}>Ohne</button>
            {:else}
              <button class="quiet accent" onclick={() => (offerTaken = true)}>Dazu</button>
            {/if}
          </div>
        {/if}
        <label class="marked field">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11z" /><circle cx="12" cy="10" r="2" />
          </svg>
          <input class="grow plain" bind:value={next.place} placeholder="Ort" aria-label="Ort" />
        </label>
        {@render placeIdea(false)}
        {@render placing(false)}
        <div class="chips">
          {#each LENGTHS as [minutes, name] (minutes)}
            <button
              class="chip"
              class:on={!t.allDay && t.minutes === minutes}
              onclick={() => change({ kind: "length", minutes })}
            >
              {name}
            </button>
          {/each}
          <button class="chip" class:on={t.allDay} onclick={() => change({ kind: "allDay", on: !t.allDay })}>
            Ganztägig
          </button>
        </div>
        {#if asks}
          <div class="marked absence">
            <AbsenceToggles free={said.free} away={said.away} onchange={(free, away) => (said = { free, away })} />
          </div>
        {/if}
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      <div class="foot">
        <button class="btn" onclick={() => go("edit")}>Mehr angeben</button>
        <button class="btn filled" onclick={save} disabled={busy || !next.title.trim()} title="Sichern (Enter)">
          {busy ? "Sichert …" : "Sichern"}
        </button>
      </div>
    {:else if step === "edit"}
      <div class="body">
        {#if own}
          <input
            class="title-field"
            data-first
            bind:value={next.title}
            placeholder={fresh ? "Was hast du vor?" : "Titel"}
            aria-label="Titel"
          />
          <div class="marked">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <circle cx="12" cy="12" r="8" /><path d="M12 8v4l3 2" />
            </svg>
            <div class="grow moments">
              {#if mayDay}
                <label class="row switch-row">
                  <span class="grow">Ganztägig</span>
                  <input
                    type="checkbox"
                    class="switch"
                    checked={t.allDay}
                    onchange={(e) => change({ kind: "allDay", on: (e.target as HTMLInputElement).checked })}
                  />
                </label>
              {/if}
              <div class="row">
                <span class="grow">Beginn</span>
                {@render dayButton("first", t.first, "Beginn")}
                {#if !t.allDay}<TimeField
                    value={t.from}
                    label="Beginn, Uhrzeit"
                    disabled={!mayTime}
                    onpick={(v) => change({ kind: "from", time: v })}
                  />{/if}
              </div>
              <div class="row">
                <span class="grow">Ende</span>
                {@render dayButton("last", t.last, "Ende")}
                {#if !t.allDay}<TimeField
                    value={t.until}
                    label="Ende, Uhrzeit"
                    disabled={!mayTime}
                    onpick={(v) => change({ kind: "until", time: v })}
                  />{/if}
              </div>
              {#if room && !t.allDay}<small>{fit(t, room.clashes, today, nowClock())}</small>{/if}
            </div>
          </div>
          <hr />
          <label class="marked field">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M12 21s-6-5.5-6-11a6 6 0 0 1 12 0c0 5.5-6 11-6 11z" /><circle cx="12" cy="10" r="2" />
            </svg>
            <input class="grow plain" bind:value={next.place} placeholder="Ort" aria-label="Ort" />
          </label>
          {@render placeIdea(false)}
        {:else}
          <h2 class="title">{content.title}</h2>
        {/if}
        <label class="marked field">
          <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M6 17h12l-2-3v-4a4 4 0 0 0-8 0v4zM10 20h4" />
          </svg>
          <select
            class="grow plain"
            data-first={own ? undefined : true}
            aria-label="Erinnerung"
            value={String(next.reminders[0] ?? "")}
            onchange={(e) => {
              const v = (e.target as HTMLSelectElement).value;
              next = { ...next, reminders: v === "" ? [] : [Number(v)] };
            }}
          >
            {#each t.allDay ? ALL_DAY : TIMED as m (m)}
              <option value={m === null ? "" : String(m)}>
                {m === null ? `Erinnerung ${reminderName(null)}` : reminderName(m)}
              </option>
            {/each}
            {#if next.reminders.length > 0 && !(t.allDay ? ALL_DAY : TIMED).includes(next.reminders[0])}
              <option value={String(next.reminders[0])}>{reminderName(next.reminders[0])}</option>
            {/if}
          </select>
        </label>
        {#if fresh}
          <label class="marked field">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M4 12a8 8 0 0 1 14-5l2 2M20 12a8 8 0 0 1-14 5l-2-2M20 4v5h-5M4 20v-5h5" />
            </svg>
            <select class="grow plain" aria-label="Wiederholung" bind:value={rule}>
              {#each RULES as r (r)}<option value={r}>{ruleName(r)}</option>{/each}
            </select>
          </label>
          {#if targets.length > 1}
            <label class="marked field">
              <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
                <path d="M4 6h16v14H4zM4 10h16M8 3v5M16 3v5" />
              </svg>
              <select
                class="grow plain"
                aria-label="Kalender"
                value={chosenTarget?.address ?? ""}
                onchange={(e) => (target = (e.target as HTMLSelectElement).value)}
              >
                {#if !chosenTarget}<option value="">Kalender wählen</option>{/if}
                {#each targets as c (c.address)}<option value={c.address}>{c.name}</option>{/each}
              </select>
            </label>
          {/if}
        {/if}
        {#if own}
          <label class="marked field top">
            <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 4h12v16H6zM9 9h6M9 13h6M9 17h3" />
            </svg>
            <textarea class="grow plain" rows="4" bind:value={next.notes} placeholder="Notiz" aria-label="Notiz"
            ></textarea>
          </label>
        {/if}
        {#if own && !fresh}
          <hr />
          <button class="quiet danger" onclick={remove} title="Termin löschen">Termin löschen</button>
        {/if}
        {#if scope}<p class="scope">{scope}</p>{/if}
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      {@render foot()}
    {:else if step === "which" && detail}
      {@const day = content.time.first}
      <div class="body">
        <h2 class="title tight">{deleting ? "Was möchtest du löschen?" : "Was soll sich ändern?"}</h2>
        <p class="quiet-text">
          {detail.repeat === "other"
            ? `${content.title} wiederholt sich.`
            : `${content.title} ist ${repeats(detail.repeat ?? "", day)}.`}
        </p>
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      <div class="column">
        {#if mayOne}
          <button
            class="btn"
            class:filled={!deleting}
            data-first
            disabled={busy}
            onclick={() => (deleting ? drop(false, false) : store(false, false))}
          >
            Nur {longDay(day, today)}
          </button>
        {/if}
        <button class="btn" disabled={busy} onclick={() => (deleting ? drop(false, true) : store(false, true))}>
          Ab {longDay(day, today)} alle folgenden
        </button>
        {#if deleting || mayAll}
          <button class="btn" disabled={busy} onclick={() => (deleting ? drop(true, false) : store(true, false))}>
            {wholeSeries(detail.repeat ?? "", day)}
          </button>
        {/if}
        <button class="btn plain-btn" onclick={back}>Abbrechen</button>
      </div>
    {:else if step === "guests"}
      <div class="body">
        <h2 class="title tight">Termin mit {guestText} löschen?</h2>
        <p class="quiet-text">Dein Kalender kann eine Absage schicken.</p>
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      <div class="foot">
        <button class="btn" data-first onclick={back}>Abbrechen</button>
        <button class="btn" disabled={busy} onclick={remove}>Löschen</button>
      </div>
    {:else if step === "where"}
      <div class="body">
        <h2 class="title tight">In welchen Kalender?</h2>
        <p class="quiet-text">Daylet merkt ihn sich für das nächste Mal.</p>
        {#each targets as c, i (c.address)}
          <button
            class="target"
            data-first={i === 0 ? true : undefined}
            disabled={busy}
            onclick={() => {
              target = c.address;
              void create();
            }}
          >
            <i class="swatch" style:background={argb(c.color) ?? "var(--sx-ink-3)"}></i>{c.name}
          </button>
        {/each}
        {#if problem}<p class="problem">{problem}</p>{/if}
      </div>
      <div class="column"><button class="btn plain-btn" onclick={back}>Abbrechen</button></div>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    z-index: 30;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: color-mix(in srgb, var(--sx-ink) 28%, transparent);
  }
  .card {
    position: relative;
    box-sizing: border-box;
    width: min(540px, 100%);
    max-height: 100%;
    display: flex;
    flex-direction: column;
    padding: 20px 22px 16px;
    background: var(--sx-raised, var(--sx-bg));
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
  }
  .body {
    flex: 0 1 auto;
    min-height: 0;
    overflow-y: auto;
    /* room for the month under a day button */
    overflow-x: visible;
    margin: 0 -6px;
    padding: 0 6px;
  }
  .x {
    position: absolute;
    top: 12px;
    right: 12px;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: none;
    cursor: pointer;
  }
  .glasses {
    position: absolute;
    top: 11px;
    right: 44px;
  }
  .x:hover {
    background: var(--sx-hover);
  }
  .x svg {
    width: 16px;
    height: 16px;
    stroke: var(--sx-ink-2);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .title {
    margin: 0 36px 10px 0;
    font-size: 23px;
    line-height: 1.25;
    font-weight: 600;
  }
  .title.tight {
    margin-bottom: 4px;
  }
  .title-field {
    box-sizing: border-box;
    width: calc(100% - 36px);
    margin-bottom: 8px;
    padding: 4px 2px;
    border: 0;
    border-bottom: 1px solid var(--sx-line);
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 23px;
    font-weight: 600;
  }
  .title-field:focus {
    outline: none;
    border-bottom-color: var(--sx-accent);
  }
  .marked {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
  }
  .marked > div:not(.grow) {
    display: flex;
    flex-direction: column;
  }
  .marked.top {
    align-items: flex-start;
  }
  .icon {
    flex: none;
    width: 22px;
    height: 22px;
    fill: none;
    stroke: var(--sx-ink-3);
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .marked.top .icon {
    margin-top: 6px;
  }
  .grow {
    flex: 1;
    min-width: 0;
  }
  small {
    font-size: 13px;
    color: var(--sx-ink-3);
  }
  .selectable {
    user-select: text;
  }
  .notes {
    white-space: pre-wrap;
    max-height: 10.5em;
    overflow-y: auto;
  }
  hr {
    margin: 8px 0;
    border: 0;
    border-top: 1px solid var(--sx-line);
  }
  .add-row {
    display: flex;
    align-items: center;
    width: 100%;
    min-height: 40px;
    padding: 0;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-3);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .add-row:hover {
    color: var(--sx-ink);
    background: var(--sx-hover);
  }
  .plus {
    width: 34px;
    padding-left: 6px;
    font-size: 20px;
  }
  .leads {
    margin: 4px 0 6px 34px;
  }
  .add input {
    box-sizing: border-box;
    width: calc(100% - 34px);
    margin: 4px 0 4px 34px;
  }
  .add input,
  .plain {
    padding: 6px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
  }
  .plain:focus,
  .add input:focus {
    outline: none;
    border-color: var(--sx-accent);
  }
  textarea.plain {
    resize: vertical;
  }
  .quiet {
    padding: 6px 10px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    cursor: pointer;
  }
  .quiet:hover {
    background: var(--sx-hover);
  }
  .accent {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .danger:hover {
    color: var(--sx-danger);
  }
  .quiet-ink {
    color: var(--sx-ink-2);
  }
  .idea {
    padding-top: 2px;
  }
  .idea small {
    display: block;
  }
  .quiet-text {
    margin: 0;
    color: var(--sx-ink-3);
  }
  .note {
    margin-top: 12px;
    font-size: 13px;
  }
  .problem {
    margin: 10px 0 0;
    color: var(--sx-accent-ink);
  }
  .scope {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--sx-ink-3);
  }
  .foot {
    display: flex;
    gap: 12px;
    padding-top: 16px;
  }
  .foot .btn {
    flex: 1;
  }
  .column {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding-top: 16px;
  }
  .btn {
    min-height: 42px;
    padding: 8px 14px;
    border: 1px solid var(--sx-line-strong);
    border-radius: 14px;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .btn:hover:not(:disabled) {
    background: var(--sx-hover);
  }
  .btn.filled {
    border-color: transparent;
    background: var(--sx-accent);
    color: var(--sx-on-accent, var(--sx-ink));
  }
  .btn.filled:hover:not(:disabled) {
    filter: brightness(1.05);
    background: var(--sx-accent);
  }
  .btn:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .plain-btn {
    border-color: transparent;
    color: var(--sx-ink-2);
  }
  .placing {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 0;
  }
  .clock {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .dash {
    color: var(--sx-ink-3);
  }
  .month-at {
    position: absolute;
    z-index: 5;
    width: 0;
  }
  .value {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 8px;
    border: 1px solid transparent;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 17px;
    cursor: pointer;
  }
  .value:hover:not(:disabled),
  .value.on {
    background: var(--sx-hover);
  }
  .value:disabled {
    cursor: default;
    color: var(--sx-ink-2);
  }
  .arrow {
    width: 11px;
    height: 8px;
    fill: none;
    stroke: var(--sx-accent-ink);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .week-row {
    display: flex;
    align-items: stretch;
    gap: 2px;
    margin: 4px 0 6px;
  }
  .turn {
    flex: none;
    width: 34px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    cursor: pointer;
  }
  .turn:hover {
    background: var(--sx-hover);
  }
  .turn svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: var(--sx-ink-2);
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .cell {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 6px 0;
    border: 0;
    border-radius: 12px;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    cursor: pointer;
  }
  .cell:hover {
    background: var(--sx-hover);
  }
  .cell.selected {
    background: var(--sx-accent-soft);
  }
  .cell.past {
    opacity: 0.5;
  }
  .cell .wd {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .cell .num {
    font-size: 16px;
  }
  .cell.today .num {
    font-weight: 700;
    color: var(--sx-accent-ink);
  }
  .cell .line {
    width: 60%;
    height: 3px;
    border-radius: 2px;
    background: var(--sx-line);
    overflow: hidden;
  }
  .cell .sun {
    display: block;
    height: 100%;
    background: var(--sx-accent);
  }
  .fit {
    min-height: 22px;
    margin: 6px 0 0;
    color: var(--sx-ink-2);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding-top: 10px;
  }
  .chip {
    min-height: 36px;
    padding: 0 12px;
    border: 1px solid var(--sx-line);
    border-radius: 12px;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--sx-hover);
  }
  .chip.on {
    border: 1.5px solid var(--sx-ink);
    color: var(--sx-ink);
  }
  .offer {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
    color: var(--sx-ink-2);
  }
  .moments {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 36px;
  }
  .switch {
    appearance: none;
    width: 40px;
    height: 22px;
    margin: 0;
    border-radius: 999px;
    background: var(--sx-line);
    position: relative;
    cursor: pointer;
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--sx-line-strong);
    transition: left 0.15s;
  }
  .switch:checked {
    background: var(--sx-accent);
  }
  .switch:checked::after {
    left: 21px;
    background: var(--sx-on-accent, var(--sx-bg));
  }
  .switch-row {
    cursor: pointer;
  }
  .target {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    min-height: 48px;
    padding: 0 10px;
    border: 0;
    border-radius: 10px;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .target:hover {
    background: var(--sx-hover);
  }
  .swatch {
    width: 10px;
    height: 10px;
    border-radius: 50%;
  }
</style>
