<script lang="ts">
  // The planner: a window of its own for *Wann passt es?* on a large screen. What the phone shows one
  // after the other stands side by side here: three months as sun bars, the time axis (or the weeks),
  // the chosen day as in the popover. Narrower, first the day goes, then the months.
  //
  // A click chooses a day, the mouse on it shows what is in it; appointments are dragged to another
  // time or day. All of it goes with the keyboard too.
  import { onMount } from "svelte";
  import {
    changeTime,
    getConnection,
    getDay,
    getEvent,
    getOutlook,
    getRoom,
    onEventsChanged,
    onPlannerDay,
    onSynced,
    reach,
    saveEvent,
    undoEvent,
    wholeSeriesPossible,
  } from "./lib/backend";
  import { Desk } from "./lib/desk.svelte";
  import { RANGES, eventsOf, matches, refOf, type Range } from "./lib/planner";
  import type { Connection, Day, FitKind, Outlook, WeekDay } from "./lib/types";
  import {
    FITS,
    connectionShort,
    dayAndMonth,
    headDate,
    hits,
    iso,
    longDay,
    minuteOf,
    phrase,
    shift,
    shiftMonth,
    weekNumber,
    weekRange,
    weekdayLong,
  } from "./lib/words";
  import ContextMenu, { type MenuItem } from "./lib/ui/ContextMenu.svelte";
  import DayCard from "./lib/ui/DayCard.svelte";
  import DayList, { type EventRef } from "./lib/ui/DayList.svelte";
  import DeskLayer from "./lib/ui/DeskLayer.svelte";
  import FreePanel from "./lib/ui/FreePanel.svelte";
  import PlannerMonths from "./lib/ui/PlannerMonths.svelte";
  import PlannerWeeks from "./lib/ui/PlannerWeeks.svelte";
  import SunBar from "./lib/ui/SunBar.svelte";
  import TimeAxis, { type Drop } from "./lib/ui/TimeAxis.svelte";

  /** Three months, whichever way their weeks fall. */
  const WEEKS = 15;
  const RANGE = "daylet.planner.range";

  const start = location.hash.split("/")[1];
  const isDate = (s: string | undefined): s is string => !!s && /^\d{4}-\d\d-\d\d$/.test(s);

  let selected = $state(isDate(start) ? start : iso(new Date()));
  // svelte-ignore state_referenced_locally
  let shownMonth = $state(firstOfMonth(selected));
  let range = $state<Range>(RANGES.find((r) => String(r.id) === localStorage.getItem(RANGE))?.id ?? 7);
  /** The first day on the time axis. */
  // svelte-ignore state_referenced_locally
  let axisFrom = $state(axisFor(selected, selected, range));
  let fit = $state<FitKind | null>(null);
  let onlyWeekend = $state(false);
  /** *Frei* & *Andere fragen* panel in place of the time axis. */
  let freeMode = $state(false);
  /** The appointment of the chosen day the keyboard is on. */
  let picked = $state<number | null>(null);

  let day = $state<Day | null>(null);
  let connection = $state<Connection | null>(null);
  let horizon = $state.raw<Outlook | null>(null);
  let days = $state.raw<Record<string, WeekDay>>({});
  let error = $state("");
  let nowMinutes = $state(minutesNow());
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);

  const desk = new Desk(() => day, load, {
    // most celebrate in the evening; another part of the day is one click away
    celebrate: (date) => {
      [fit, onlyWeekend] = ["evening", false];
      select(date);
    },
  });
  let list = $state<DayList>();
  const today = $derived(day?.today ?? iso(new Date()));

  function minutesNow(): number {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  function firstOfMonth(date: string): string {
    return date.slice(0, 8) + "01";
  }

  function monday(date: string): string {
    const [y, m, d] = date.split("-").map(Number);
    return shift(date, -((new Date(y, m - 1, d).getDay() + 6) % 7));
  }

  /** Where the axis begins so that `date` is on it: a whole week, else as it stands if it can. */
  function axisFor(date: string, from: string, r: Range): string {
    if (r === 7 || r === "w") return monday(date);
    return from <= date && date <= shift(from, r - 1) ? from : date;
  }

  // ---- reading -----------------------------------------------------------------------------------

  /** Only the last load counts: what was asked for later must not be overwritten by an earlier answer. */
  let loads = 0;
  async function load(): Promise<void> {
    const mine = ++loads;
    void reach(selected);
    void reach(shiftMonth(shownMonth, 2));
    try {
      const [d, c, o, axis] = await Promise.all([
        getDay(selected),
        getConnection(),
        getOutlook(shownMonth, WEEKS),
        getOutlook(axisFrom, 2),
      ]);
      if (mine !== loads) return;
      [day, connection, horizon] = [d, c, o];
      days = Object.fromEntries([...o.weeks, ...axis.weeks].flat().map((x) => [x.date, x]));
      error = "";
    } catch (e) {
      if (mine === loads) error = String(e);
    }
  }

  const axisDays = $derived(
    range === "w"
      ? []
      : Array.from({ length: range }, (_, i) => days[shift(axisFrom, i)]).filter((d) => d !== undefined),
  );
  const seen = $derived<[string, string] | null>(range === "w" ? null : [axisFrom, shift(axisFrom, range - 1)]);
  const unread = $derived(!!connection?.address && !connection.readAt);

  // ---- looking for a time ------------------------------------------------------------------------

  const looking = $derived(fit !== null || onlyWeekend);
  const hit = $derived((d: WeekDay) => looking && d.date >= today && matches(d, fit, onlyWeekend));
  const dim = $derived((d: WeekDay) => looking && !(d.date >= today && matches(d, fit, onlyWeekend)));
  const found = $derived(
    (horizon?.weeks ?? []).flat().filter((d) => d.date < shiftMonth(shownMonth, 3) && d.date >= shownMonth && hit(d))
      .length,
  );
  const looked = $derived(horizon?.windows.find((w) => w.kind === fit) ?? null);
  const lookedMinutes = $derived<[number, number] | null>(looked && [minuteOf(looked.from), minuteOf(looked.until)]);

  function nextFit(): void {
    const all: (FitKind | null)[] = [null, ...(Object.keys(FITS) as FitKind[])];
    fit = all[(all.indexOf(fit) + 1) % all.length];
  }

  // ---- moving about ------------------------------------------------------------------------------

  function select(date: string): void {
    if (date !== selected) picked = null;
    selected = date;
    axisFrom = axisFor(date, axisFrom, range);
    if (date < shownMonth || date >= shiftMonth(shownMonth, 3)) shownMonth = firstOfMonth(date);
    void load();
  }

  function setRange(to: Range): void {
    range = to;
    localStorage.setItem(RANGE, String(to));
    card = null;
    // three days begin with the chosen one
    axisFrom = axisFor(selected, selected, to);
    void load();
  }

  function openDay(date: string): void {
    card = null;
    range = 1;
    localStorage.setItem(RANGE, "1");
    select(date);
  }

  /** The axis one length on; the chosen day goes along. */
  function turn(by: number): void {
    const length = range === "w" ? 7 : range;
    axisFrom = shift(axisFrom, by * length);
    select(shift(selected, by * length));
  }

  function turnMonths(by: number): void {
    shownMonth = shiftMonth(shownMonth, by);
    card = null;
    void load();
  }

  let zoomUntil = 0;
  function onzoomwheel(e: WheelEvent): void {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const now = performance.now();
    if (desk.sheet || desk.prep || Math.abs(e.deltaY) < 1 || now < zoomUntil) return;
    zoomUntil = now + 250;
    const to = RANGES[RANGES.findIndex((r) => r.id === range) + (e.deltaY < 0 ? -1 : 1)];
    if (to) setRange(to.id);
  }

  // ---- the look at a day -------------------------------------------------------------------------

  let card = $state<{ date: string; at: DOMRect } | null>(null);
  let cardTimer: ReturnType<typeof setTimeout> | undefined;

  /** The mouse came to a day, or left it (null): the card follows a moment later. */
  function hover(at: HTMLElement | null, date: string): void {
    clearTimeout(cardTimer);
    cardTimer = setTimeout(
      () => (card = at?.isConnected && !menu ? { date, at: at.getBoundingClientRect() } : null),
      at ? (card ? 120 : 350) : 180,
    );
  }

  function holdCard(held: boolean): void {
    clearTimeout(cardTimer);
    if (!held) cardTimer = setTimeout(() => (card = null), 180);
  }

  /** *Termin hier*: at the time looked for, or at `at`. */
  function newOn(date: string, at: string | null = looked?.suggest ?? null): void {
    card = null;
    select(date);
    if (day?.source === "example") sayWhereToConnect();
    else desk.newEvent(date, at);
  }

  function sayWhereToConnect(): void {
    desk.show("Einen Kalender verbindest du im kleinen Fenster unter Menü, Verbindungen.");
  }

  // ---- menus -------------------------------------------------------------------------------------

  function dayMenu(e: MouseEvent, date: string, at: string | null = null): void {
    clearTimeout(cardTimer);
    card = null;
    const time = at ?? looked?.suggest ?? null;
    menu = {
      x: e.clientX,
      y: e.clientY,
      items: [
        { label: time ? `Termin hier, ${time}` : "Termin hier", act: () => newOn(date, time) },
        { label: "Tag öffnen", act: () => openDay(date) },
      ],
    };
  }

  function eventMenu(e: MouseEvent, ref: EventRef): void {
    const items: MenuItem[] = [{ label: "Termin ansehen", keys: "Klick", act: () => desk.openEvent(ref) }];
    if (ref.calendar)
      items.push(
        { label: "Verschieben", keys: "V", act: () => desk.openEvent(ref, "move") },
        { label: "Bearbeiten", keys: "B", act: () => desk.openEvent(ref, "edit") },
        { label: "Löschen", keys: "Entf", act: () => desk.openEvent(ref, "delete") },
      );
    menu = { x: e.clientX, y: e.clientY, items };
  }

  // ---- dragging ----------------------------------------------------------------------------------

  let moving = false;

  /**
   * An appointment was let go elsewhere. A single one of the user's own is written at once and can be
   * had back; for a series or with guests the sheet asks as it does after *Verschieben*.
   */
  async function drop(d: Drop): Promise<void> {
    const ref = refOf(d.event, d.date);
    if (moving || !ref.calendar) return;
    moving = true;
    try {
      const begins = ref.slot?.start ?? null;
      const detail = await getEvent(ref.calendar, ref.uid, ref.date, begins);
      if (!detail) return desk.show(`„${ref.title}“ ist nicht mehr da.`);
      if (!detail.writable) return desk.show(`„${ref.title}“ steht in einem Kalender, den du nur lesen kannst.`);
      if (detail.invitedBy) return desk.show(`„${ref.title}“ kann nur ${detail.invitedBy} verschieben.`);
      const old = detail.content.time;
      let time = d.days ? await changeTime(old, { kind: "shiftDay", days: d.days }) : old;
      if (d.from) time = await changeTime(time, { kind: "from", time: d.from });
      const next = { ...detail.content, time };
      if (detail.series || detail.guests > 0) {
        const asks = detail.series && detail.singleFree && (await wholeSeriesPossible(old, time));
        desk.openEvent(ref, "view", {
          next,
          step: asks ? "which" : "move",
          rule: null,
          target: null,
          offerTaken: false,
          said: { free: false, away: false },
        });
        return;
      }
      await saveEvent(detail.calendar, ref.uid, ref.date, begins, next, false);
      const { clashes } = await getRoom(time, ref.uid, time.first);
      const where = `Verschoben auf ${dayAndMonth(time.first, today)}${time.allDay ? "" : `, ${time.from}`}`;
      select(time.first);
      desk.written(where + (clashes.length ? ` · überschneidet sich mit ${clashes.join(", ")}` : ""), undoEvent);
    } catch (e) {
      desk.show(String(e));
      void load();
    } finally {
      moving = false;
    }
  }

  // ---- keys --------------------------------------------------------------------------------------

  const own = $derived(eventsOf(days[selected]));
  const pickedRef = $derived(picked !== null && own[picked] ? refOf(own[picked], selected) : null);

  function pick(by: number): void {
    if (own.length === 0) return;
    picked = picked === null ? (by > 0 ? 0 : own.length - 1) : (picked + by + own.length) % own.length;
  }

  function onkey(e: KeyboardEvent): void {
    if (desk.sheet || desk.prep || menu || e.defaultPrevented) return;
    const el = e.target as HTMLElement;
    const typing = el.tagName === "INPUT" || el.tagName === "TEXTAREA";
    if (e.key === "z" && e.ctrlKey && !typing && desk.toast?.undo) {
      e.preventDefault();
      desk.toast.undo();
      return;
    }
    if (typing || e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Escape") {
      if (card) card = null;
      else if (picked !== null) picked = null;
      else [fit, onlyWeekend] = [null, false];
      return;
    }
    const at = pickedRef;
    const editable = at?.calendar ? at : null;
    const keys: Record<string, (() => void) | null> = {
      ArrowLeft: () => select(shift(selected, -1)),
      ArrowRight: () => select(shift(selected, 1)),
      ArrowUp: () => pick(-1),
      ArrowDown: () => pick(1),
      PageUp: () => select(shift(selected, -7)),
      PageDown: () => select(shift(selected, 7)),
      Home: () => select(today),
      t: () => select(today),
      "1": () => setRange(1),
      "3": () => setRange(3),
      "7": () => setRange(7),
      w: () => setRange("w"),
      f: nextFit,
      n: () => newOn(selected),
      Enter: at && (() => desk.openEvent(at)),
      " ": at && (() => void list?.openChip(at.uid, at.date)),
      v: editable && (() => desk.openEvent(editable, "move")),
      b: editable && (() => desk.openEvent(editable, "edit")),
      Delete: editable && (() => desk.openEvent(editable, "delete")),
    };
    const act = keys[e.key];
    if (!act) return;
    e.preventDefault();
    clearTimeout(cardTimer);
    card = null;
    act();
  }

  onMount(() => {
    void load();
    void onEventsChanged(() => void load());
    void onSynced(async () => (connection = await getConnection()));
    void onPlannerDay(select);
    window.addEventListener("wheel", onzoomwheel, { passive: false });
    let date = iso(new Date());
    const timer = setInterval(() => {
      nowMinutes = minutesNow();
      // the window may stay open over midnight
      if (iso(new Date()) !== date) {
        date = iso(new Date());
        void load();
      }
    }, 60_000);
    return () => {
      clearInterval(timer);
      clearTimeout(cardTimer);
      window.removeEventListener("wheel", onzoomwheel);
    };
  });
</script>

<svelte:window onkeydown={onkey} />

<div class="shell">
  <header class="sx-chrome">
    <div class="turns">
      <button class="turn" aria-label="Zurück" title="Zurückblättern" onclick={() => turn(-1)}>‹</button>
      <button class="btn" class:faint={selected === today} title="Heute (T)" onclick={() => select(today)}>
        Heute
      </button>
      <button class="turn" aria-label="Weiter" title="Weiterblättern" onclick={() => turn(1)}>›</button>
    </div>
    <h1>
      {#if range === 1}
        <strong>{weekdayLong(selected)}</strong> {headDate(selected, today)}
      {:else}
        <strong>KW {weekNumber(axisFrom)}</strong>
        {weekRange(axisFrom, shift(axisFrom, range === 3 ? 2 : 6))}
      {/if}
    </h1>
    <div class="pills" role="group" aria-label="Zeitraum">
      {#each RANGES as r (r.id)}
        <button
          class:on={range === r.id}
          aria-pressed={range === r.id}
          aria-label={r.name}
          title={`${r.name} (${r.key}, Strg+Mausrad)`}
          onclick={() => setRange(r.id)}
        >
          {r.label}
        </button>
      {/each}
    </div>
    <div class="filters" role="group" aria-label="Wann passt es?">
      {#each Object.entries(FITS) as [kind, label] (kind)}
        <button
          class="btn"
          class:on={fit === kind}
          aria-pressed={fit === kind}
          title={`Tage zeigen, an denen das frei ist: ${label} (F)`}
          onclick={() => (fit = fit === kind ? null : (kind as FitKind))}
        >
          {label}
        </button>
      {/each}
      <button
        class="btn"
        class:on={onlyWeekend}
        aria-pressed={onlyWeekend}
        onclick={() => (onlyWeekend = !onlyWeekend)}
      >
        Nur Wochenende
      </button>
      <button
        class="btn"
        class:on={freeMode}
        aria-pressed={freeMode}
        title="Freie Zeiten nach Dauer suchen und andere fragen"
        onclick={() => (freeMode = !freeMode)}
      >
        Frei &amp; Fragen
      </button>
    </div>
    <button class="btn new" title="Neuer Termin am gewählten Tag (N)" onclick={() => newOn(selected)}>+ Termin</button>
  </header>

  {#if unread}
    <p class="note">
      {connection?.problem ? "Deine Termine konnten noch nicht geladen werden." : "Deine Termine werden geladen …"}
    </p>
  {:else if error}
    <p class="note">{error}</p>
  {/if}

  <div class="columns">
    <aside class="months">
      <div class="months-top">
        <button class="turn" aria-label="Früher" title="Einen Monat früher" onclick={() => turnMonths(-1)}>‹</button>
        <span>{looking ? hits(found) : "Drei Monate"}</span>
        <button class="turn" aria-label="Später" title="Einen Monat später" onclick={() => turnMonths(1)}>›</button>
      </div>
      <div class="months-list">
        <PlannerMonths
          shown={shownMonth}
          {days}
          {today}
          {selected}
          range={seen}
          {hit}
          {dim}
          onselect={select}
          onopenday={openDay}
          onhover={hover}
          onmenu={dayMenu}
        />
      </div>
    </aside>

    <main>
      {#if freeMode}
        <FreePanel {today} startFrom={selected} {desk} onpick={(date, at) => newOn(date, at)} onselect={select} />
      {:else if range === "w" && horizon}
        <PlannerWeeks
          weeks={horizon.weeks}
          routine={horizon.routine}
          {today}
          {nowMinutes}
          {selected}
          {hit}
          {dim}
          onselect={select}
          onopenday={openDay}
          onhover={hover}
          onmenu={dayMenu}
        />
      {:else if axisDays.length}
        <TimeAxis
          days={axisDays}
          {today}
          {nowMinutes}
          {selected}
          picked={picked !== null && own[picked] ? { uid: own[picked].uid, date: selected } : null}
          window={lookedMinutes}
          {hit}
          {dim}
          onselect={select}
          onopenday={openDay}
          onopen={desk.openEvent}
          ondrop={drop}
          ondaymenu={dayMenu}
          oneventmenu={eventMenu}
        />
      {/if}
    </main>

    {#if day}
      <aside class="chosen">
        <div class="chosen-head">
          <h2>{longDay(day.date, today)}</h2>
          <SunBar
            sun={day.sun}
            past={day.date < today}
            now={day.date === today ? nowMinutes : null}
            label={longDay(day.date, today)}
          />
          <p>{phrase(day.sun.phrase, day.date === today)}</p>
        </div>
        <div class="chosen-list">
          <DayList
            {day}
            bind:this={list}
            {desk}
            ontoggle={desk.toggle}
            onintend={desk.intend}
            onadd={desk.add}
            onprep={desk.openPrep}
            onsettle={desk.settle}
            onlearn={desk.learn}
            onselect={select}
            onopen={desk.openEvent}
            onconnect={sayWhereToConnect}
          />
        </div>
      </aside>
    {/if}
  </div>

  {#if card && days[card.date] && !menu && !desk.sheet && !desk.prep}
    {@const c = card}
    {#key c}
      <DayCard
        day={days[c.date]}
        {today}
        at={c.at}
        suggest={looked?.suggest ?? null}
        onopenday={() => openDay(c.date)}
        onnew={() => newOn(c.date)}
        onhold={holdCard}
      />
    {/key}
  {/if}
  {#if menu}
    <ContextMenu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />
  {/if}
  <DeskLayer
    {desk}
    {today}
    onshow={(date) => {
      if (date !== selected) select(date);
    }}
    onchanged={load}
  />

  <footer class="sx-chrome">
    <span>{connectionShort(connection, today)}</span>
    <span class="hint">
      ←/→ Tag · ↑/↓ Termin · Enter öffnet · Leertaste Chip · N neu · F Filter · 1 3 7 W Zeitraum · T heute
    </span>
  </footer>
</div>

<style>
  .shell {
    position: relative;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--sx-bg);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    padding: 8px 12px;
    border-bottom: 1px solid var(--sx-line);
  }
  h1 {
    flex: 1;
    min-width: 150px;
    margin: 0;
    font-size: 17px;
    font-weight: 400;
    white-space: nowrap;
  }
  .turns,
  .filters {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .turn {
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    font-size: 19px;
    color: var(--sx-ink-2);
    cursor: pointer;
  }
  .turn:hover {
    background: var(--sx-hover);
  }
  .btn {
    padding: 5px 10px;
    border: 1px solid var(--sx-line);
    border-radius: 999px;
    background: none;
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
  }
  .btn:hover {
    background: var(--sx-hover);
  }
  .btn.on {
    border-color: var(--sx-accent);
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    font-weight: 700;
  }
  .btn.faint {
    color: var(--sx-ink-3);
  }
  .btn.new {
    border-color: transparent;
    background: var(--sx-accent);
    color: var(--sx-on-accent, var(--sx-ink));
    font-weight: 700;
  }
  .pills {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--sx-ink) 8%, transparent);
  }
  .pills button {
    min-width: 28px;
    height: 24px;
    padding: 0 9px;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--sx-ink-2);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }
  .pills button.on {
    background: var(--sx-bg);
    color: var(--sx-accent-ink);
    font-weight: 700;
  }
  .note {
    margin: 0;
    padding: 6px 14px;
    background: var(--sx-accent-soft);
  }
  .columns {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .months {
    flex: none;
    width: 264px;
    display: flex;
    flex-direction: column;
    background: var(--dl-band);
    border-right: 1px solid var(--sx-line);
  }
  .months-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 8px 0;
    font-weight: 600;
  }
  .months-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 8px 12px 4px;
  }
  main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .chosen {
    flex: none;
    width: 330px;
    display: flex;
    flex-direction: column;
    border-left: 1px solid var(--sx-line);
  }
  .chosen-head {
    padding: 10px 16px 8px;
    background: var(--dl-band);
    border-bottom: 1px solid var(--sx-line);
  }
  .chosen-head h2 {
    margin: 0 0 8px;
    font-size: 15px;
  }
  .chosen-head p {
    margin: 6px 0 0;
    min-height: 17px;
    font-weight: 600;
  }
  .chosen-list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 5px 12px;
    font-size: 11.5px;
    color: var(--sx-ink-2);
    border-top: 1px solid var(--sx-line);
    white-space: nowrap;
    overflow: hidden;
  }
  .hint {
    color: var(--sx-ink-3);
  }
  @media (max-width: 1060px) {
    .chosen {
      display: none;
    }
  }
  @media (max-width: 740px) {
    .months {
      display: none;
    }
  }
</style>
