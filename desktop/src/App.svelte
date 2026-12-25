<script lang="ts">
  // The popover: one column (app-beschreibung.md §2, §7). Head with the logo and the day picker, the
  // sun band, then *Heute* and *Voraus*; a status bar at the foot. The logo opens the search; there it
  // turns into the way back. The menu holds three pages (§8): Verbindungen, Einstellungen, Typen &
  // Katalog. Esc closes the menu, goes back, and on the main view hides the popover.
  import { onMount, tick } from "svelte";
  import {
    answerStart,
    getConnection,
    getDiagnosticsInfo,
    getStartQuestion,
    getStorageError,
    getDay,
    hidePopover,
    openPlanner,
    onEventsChanged,
    onSynced,
    onOpenDay,
    onShown,
    onHidden,
    setPinned,
    reach,
  } from "./lib/backend";
  import type { Connection, Day, PartOfDay } from "./lib/types";
  import {
    PHASES,
    connectionShort,
    headDate,
    phaseAt,
    shift,
    shiftMonth,
    weekRange,
    weekday,
    weekdayLong,
  } from "./lib/words";
  import { Desk } from "./lib/desk.svelte";
  import Logo from "./lib/ui/Logo.svelte";
  import DeskLayer from "./lib/ui/DeskLayer.svelte";
  import MonthPicker from "./lib/ui/MonthPicker.svelte";
  import SunBand from "./lib/ui/SunBand.svelte";
  import ZoomPills, { ZOOMS, type Zoom } from "./lib/ui/ZoomPills.svelte";
  import PhaseBand from "./lib/ui/PhaseBand.svelte";
  import MonthBand from "./lib/ui/MonthBand.svelte";
  import MonthPreps from "./lib/ui/MonthPreps.svelte";
  import WeekList from "./lib/ui/WeekList.svelte";
  import DayList from "./lib/ui/DayList.svelte";
  import ConnectionsView from "./lib/ui/ConnectionsView.svelte";
  import SearchView from "./lib/ui/SearchView.svelte";
  import TypesView from "./lib/ui/TypesView.svelte";
  import SettingsView from "./lib/ui/SettingsView.svelte";
  import StartCard from "./lib/ui/StartCard.svelte";
  import ExampleCard from "./lib/ui/ExampleCard.svelte";

  type View = "day" | "week" | "search" | "connections" | "settings" | "types";
  const PAGES: Record<string, string> = {
    search: "Suche",
    connections: "Verbindungen",
    settings: "Einstellungen",
    types: "Typen & Katalog",
  };

  let day = $state<Day | null>(null);
  let connection = $state<Connection | null>(null);
  /** Ask once whether Daylet should remind and start at login. */
  let startQuestion = $state(false);
  /** Sample-day preview card and tray-fallback card (dismissed once per device). */
  let exampleDismissed = $state(
    typeof localStorage !== "undefined" && localStorage.getItem("daylet.example_dismissed") === "1",
  );
  let trayMissing = $state(false);
  let trayDismissed = $state(
    typeof localStorage !== "undefined" && localStorage.getItem("daylet.tray_dismissed") === "1",
  );
  let copiedToggle = $state(false);

  function dismissExample(): void {
    exampleDismissed = true;
    try {
      localStorage.setItem("daylet.example_dismissed", "1");
    } catch {
      // ignore storage errors
    }
  }
  function dismissTray(): void {
    trayDismissed = true;
    try {
      localStorage.setItem("daylet.tray_dismissed", "1");
    } catch {
      // ignore storage errors
    }
  }
  async function copyToggleCmd(): Promise<void> {
    try {
      await navigator.clipboard.writeText("daylet --toggle");
      copiedToggle = true;
      setTimeout(() => (copiedToggle = false), 2000);
    } catch {
      // Clipboard unavailable
    }
  }
  /** The account's form holds something: stay there when the popover is shown again. */
  let connecting = $state(false);
  let selected = $state<string | undefined>(undefined);
  // `#search`, `#week`, `#types`, `#month`, `#phases`, `#month-zoom` … open that view at once (browser
  // preview, screenshots).
  const start = location.hash.slice(1);
  let view = $state<View>(start === "week" || start in PAGES ? (start as View) : "day");
  /** How close the day view looks: the parts of the day, the day, the month. */
  let zoom = $state<Zoom>(start === "phases" ? "t" : start === "month-zoom" ? "m" : "w");
  let phase = $state<PartOfDay>(phaseAt(minutesNow()));
  /** The first of the month at zoom level M; a week of the month before does not turn it. */
  let shownMonth = $state("");
  /** The month under the date in the head, to choose any day. */
  let menuOpen = $state(false);
  let choosing = $state(start === "month");
  /** The sheet, the note at the bottom and what is done to a day: the same as in the planner. */
  const desk = new Desk(() => day, load, {
    celebrate: (date) => void openPlanner(date),
    calendars: () => open("connections"),
  });
  let list = $state<DayList>();
  let query = $state("");
  /** A hit of the search or a reminder: shown on its day as soon as the day has it. */
  let seek: { date: string; uid: string } | null = null;
  /** A type found by the search. */
  let soughtType = $state<string | null>(null);
  let error = $state("");
  let storageError = $state<string | null>(null);
  let nowMinutes = $state(minutesNow());

  function minutesNow(): number {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  /** Only the last load counts: a day asked for later must not be overwritten by an earlier answer. */
  let loads = 0;

  async function load(): Promise<void> {
    const mine = ++loads;
    if (selected) void reach(selected);
    try {
      const [d, c, q, se] = await Promise.all([
        getDay(selected),
        getConnection(),
        getStartQuestion(),
        storageError === null ? getStorageError() : Promise.resolve(storageError),
      ]);
      if (mine !== loads) return;
      [day, connection, startQuestion, storageError] = [d, c, q, se];
      shownMonth ||= firstOfMonth(d.date);
      error = "";
      await tick();
      point();
    } catch (e) {
      if (mine === loads) error = String(e);
    }
  }

  /** Brings the event in view that was looked for; a day far away gets its events only later. */
  function point(): void {
    if (!seek) return;
    if (day?.date !== seek.date) {
      seek = null;
      return;
    }
    const row = document.querySelector<HTMLElement>(`[data-uid="${CSS.escape(seek.uid)}"]`);
    if (!row) return;
    seek = null;
    row.scrollIntoView({ block: "center" });
    row.classList.add("flash");
    setTimeout(() => row.classList.remove("flash"), 1600);
  }

  /** The day of an event, with the event in view. */
  function showEvent(date: string, uid: string | null): Promise<void> {
    [view, zoom] = ["day", "w"];
    menuOpen = false;
    choosing = false;
    selected = date;
    shownMonth = firstOfMonth(date);
    seek = uid ? { date, uid } : null;
    return load();
  }

  function firstOfMonth(date: string): string {
    return date.slice(0, 8) + "01";
  }

  function setZoom(to: Zoom): void {
    if (!day) return;
    choosing = false;
    if (to === "m") shownMonth = firstOfMonth(day.date);
    if (to === "t" && zoom !== "t") phase = day.date === day.today ? phaseAt(nowMinutes) : "morning";
    view = "day";
    zoom = to;
  }

  /** One level closer (-1) or farther (1). */
  function zoomBy(by: number): void {
    const to = ZOOMS[ZOOMS.findIndex((z) => z.id === zoom) + by];
    if (to) setZoom(to.id);
  }

  /** The part of the day before or after, on into the next day. */
  function stepPhase(by: number): void {
    const parts = Object.keys(PHASES) as PartOfDay[];
    const next = parts.indexOf(phase) + by;
    phase = parts[(next + parts.length) % parts.length];
    if (next < 0) step(-1);
    else if (next >= parts.length) step(1);
  }

  /** At zoom level M another month: today if it holds it, else its first. */
  function stepMonth(by: number): void {
    if (!day) return;
    shownMonth = shiftMonth(shownMonth, by);
    selected = shownMonth === firstOfMonth(day.today) ? day.today : shownMonth;
    void load();
  }

  function openDay(date: string): void {
    zoom = "w";
    select(date);
  }

  /** Strg and the wheel zoom, not the page. */
  let zoomUntil = 0;
  function onzoomwheel(e: WheelEvent): void {
    if (!e.ctrlKey) return;
    e.preventDefault();
    const now = performance.now();
    if (desk.sheet || desk.prep || view !== "day" || Math.abs(e.deltaY) < 1 || now < zoomUntil) return;
    zoomUntil = now + 250;
    zoomBy(e.deltaY < 0 ? -1 : 1);
  }

  /** Days later or earlier (-7, 7: the same weekday in another week); the view stays (day or week). */
  function step(days: number): void {
    if (!day) return;
    selected = shift(day.date, days);
    if (zoom === "m") shownMonth = firstOfMonth(selected);
    void load();
  }

  function select(date: string): void {
    selected = date;
    if (date) shownMonth = firstOfMonth(date);
    choosing = false;
    if (view === "week") [view, zoom] = ["day", "w"];
    void load();
  }

  function newEvent(): void {
    if (!day) return;
    choosing = false;
    menuOpen = false;
    if (day.source === "example") {
      open("connections");
      desk.show("Für eigene Termine verbinde zuerst deinen Kalender.");
      return;
    }
    desk.newEvent(day.date);
  }

  async function onstart(remind: boolean, atLogin: boolean): Promise<void> {
    try {
      await answerStart(remind, atLogin);
      desk.show(remind ? "Daylet erinnert dich jetzt." : atLogin ? "Daylet startet beim Anmelden." : "Bleibt aus.");
    } catch (e) {
      desk.show(String(e));
    }
    await load();
  }

  function open(v: View): void {
    soughtType = null;
    view = v;
    menuOpen = false;
    desk.toast = null;
  }

  /** Typing in a field: the keys are the field's. */
  function typing(e: KeyboardEvent): boolean {
    const t = e.target as HTMLElement | null;
    return !!t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable);
  }

  // Pinned, Daylet stays open (the sidebar in front) when another window gets the focus.
  let pinned = $state(false);
  function pin(): void {
    pinned = !pinned;
    void setPinned(pinned);
  }

  function onkey(e: KeyboardEvent): void {
    if (desk.sheet || desk.prep) return;
    if (e.key === "z" && e.ctrlKey && !typing(e) && desk.toast?.undo) {
      e.preventDefault();
      desk.toast.undo();
      return;
    }
    if (e.key === "f" && e.ctrlKey) {
      e.preventDefault();
      choosing = false;
      open("search");
      return;
    }
    if (e.key === "Escape") {
      if (choosing) choosing = false;
      else if (menuOpen) menuOpen = false;
      else if (view !== "day") view = "day";
      else if (zoom !== "w") zoom = "w";
      else void hidePopover();
      return;
    }
    if (typing(e) || e.ctrlKey || e.altKey || e.metaKey || choosing || menuOpen) return;
    if (view !== "day" && view !== "week") return;
    const sideways = (by: number) => {
      if (view === "week" || e.shiftKey) step(by * 7);
      else if (zoom === "t") stepPhase(by);
      else if (zoom === "m") stepMonth(by);
      else step(by);
    };
    const keys: Record<string, () => void> = {
      ArrowLeft: () => sideways(-1),
      ArrowRight: () => sideways(1),
      "1": () => setZoom("t"),
      "2": () => setZoom("w"),
      "3": () => setZoom("m"),
      "+": () => zoomBy(-1),
      "-": () => zoomBy(1),
      ArrowUp: () => list?.step(-1),
      ArrowDown: () => list?.step(1),
      PageUp: () => step(-7),
      PageDown: () => step(7),
      Home: () => select(day?.today ?? ""),
      t: () => select(day?.today ?? ""),
      w: () => (view = view === "week" ? "day" : "week"),
      m: () => (choosing = true),
      n: newEvent,
      p: () => void openPlanner(day?.date ?? null),
    };
    const act = keys[e.key];
    if (!act) return;
    e.preventDefault();
    act();
  }

  /** A press anywhere but on the menu or its button closes it. */
  function closeMenu(e: PointerEvent): void {
    if (menuOpen && !(e.target as Element).closest("[data-menu]")) menuOpen = false;
  }

  onMount(() => {
    void load();
    void getDiagnosticsInfo()
      .then((info) => (trayMissing = !info.tray_available))
      .catch(() => {});
    void onEventsChanged(() => void load());
    void onSynced(async () => (connection = await getConnection()));
    // a click on a reminder: its day, the event in view
    void onOpenDay((date, uid) => {
      desk.sheet = desk.prep = null;
      void showEvent(date, uid);
    });
    void onHidden(() => (pinned = false));
    void onShown(() => {
      // Each time the popover opens: today, fresh.
      if (!(view === "connections" && connecting)) {
        selected = undefined;
        [view, zoom, shownMonth] = ["day", "w", ""];
        query = "";
        seek = null;
        menuOpen = false;
        choosing = false;
      }
      nowMinutes = minutesNow();
      void load();
    });
    window.addEventListener("wheel", onzoomwheel, { passive: false });
    const timer = setInterval(() => (nowMinutes = minutesNow()), 60_000);
    return () => {
      clearInterval(timer);
      window.removeEventListener("wheel", onzoomwheel);
    };
  });

  /** An account, but nothing of it yet: an empty day would look like a free one. */
  const unread = $derived(!!connection?.address && !connection.readAt);
</script>

<svelte:window onkeydown={onkey} onpointerdowncapture={closeMenu} onblur={() => (menuOpen = false)} />

<div class="shell">
  <header class="head sx-chrome">
    {#if view === "day" || view === "week"}
      <Logo label="Suchen" onclick={() => open("search")} />
      {#if day}
        <div class="head-day">
          <button
            class="date"
            class:on={choosing}
            data-month-opener
            title="Tag wählen (M)"
            aria-expanded={choosing}
            onclick={() => (choosing = !choosing)}
          >
            {#if view === "week"}
              <strong>KW {day.weekNumber}</strong>
              {weekRange(day.week[0].date, day.week[6].date)}
            {:else}
              <!-- with a year behind it, the long name has no room -->
              <strong>
                {day.date.slice(0, 4) === day.today.slice(0, 4) ? weekdayLong(day.date) : weekday(day.date)}
              </strong>
              {headDate(day.date, day.today)}
            {/if}
            <svg class="arrow" viewBox="0 0 12 8" aria-hidden="true"><path d="M2 2l4 4 4-4" /></svg>
          </button>
          {#if day.date !== day.today}
            <button class="to-today" title="Zurück zu heute (T)" onclick={() => select(day!.today)}>Heute</button>
          {/if}
          {#if view === "day"}<ZoomPills {zoom} onzoom={setZoom} />{/if}
          {#if choosing}
            <MonthPicker chosen={day.date} today={day.today} onpick={select} onclose={() => (choosing = false)} />
          {/if}
        </div>
      {/if}
    {:else}
      <Logo back label="Zurück zum Tag" onclick={() => open("day")} />
      <span class="view-title">{PAGES[view]}</span>
    {/if}
    {#if view === "day" || view === "week"}
      <button
        class="menu-btn"
        aria-label="Planer"
        title="Planer öffnen (P)"
        onclick={() => openPlanner(day?.date ?? null)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5h16v15H4zM4 10h16M9.5 10v10M15 10v10" /></svg>
      </button>
      <button class="menu-btn" aria-label="Neuer Termin" title="Neuer Termin (N)" onclick={newEvent}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14" /></svg>
      </button>
    {/if}
    <button
      class="menu-btn"
      class:on={menuOpen}
      data-menu
      aria-label="Menü"
      aria-expanded={menuOpen}
      onclick={() => (menuOpen = !menuOpen)}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16" /></svg>
    </button>
    <button
      class="menu-btn pin"
      class:on={pinned}
      aria-pressed={pinned}
      aria-label="Anheften"
      title={pinned ? "Angeheftet: bleibt, wenn du woanders klickst" : "Anheften: bleibt, wenn du woanders klickst"}
      onclick={pin}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 17v5" /><path
          d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"
        />
      </svg>
    </button>
    {#if menuOpen}
      <div class="menu" role="menu" data-menu>
        <button role="menuitem" onclick={() => open("connections")}>
          Verbindungen<span class="meta">Kalender, Kontakte</span>
        </button>
        <button role="menuitem" onclick={() => open("settings")}>
          Einstellungen<span class="meta">Erinnerungen, Start</span>
        </button>
        <button role="menuitem" onclick={() => open("types")}>
          Typen &amp; Katalog<span class="meta">Vorbereitungen je Art</span>
        </button>
      </div>
    {/if}
  </header>

  {#if storageError}
    <div class="storage-warn" role="alert">
      Eigene Daten konnten nicht geöffnet werden – Änderungen werden nicht gespeichert.
    </div>
  {/if}

  {#if trayMissing && !trayDismissed}
    <div class="ask">
      <article class="tray-card" aria-label="Hinweis zum Tray">
        <div class="tray-kicker">Hinweis</div>
        <div class="tray-title">Kein Platz in der Leiste?</div>
        <p>
          Dein Desktop zeigt gerade keine Tray-Symbole (unter GNOME hilft die Erweiterung „AppIndicator“). Bis dahin
          erreichst du Daylet über das Anwendungsmenü oder per Tastenkürzel.
        </p>
        <div class="tray-row">
          <button type="button" class="tray-take" onclick={() => void copyToggleCmd()}>
            {copiedToggle ? "✓ Kopiert" : "Befehl kopieren (daylet --toggle)"}
          </button>
          <button type="button" onclick={dismissTray}>Verstanden</button>
        </div>
      </article>
    </div>
  {/if}

  {#if view === "search"}
    <main class="scroll">
      <SearchView
        bind:query
        today={day?.today ?? ""}
        onevent={(h) => void showEvent(h.show, h.uid)}
        ontype={(id) => {
          open("types");
          soughtType = id;
        }}
      />
    </main>
  {:else if view === "types"}
    <main class="scroll"><TypesView sought={soughtType} {desk} onchange={load} /></main>
  {:else if view === "connections"}
    <main class="scroll">
      {#if startQuestion}<StartCard onanswer={onstart} />{/if}
      <ConnectionsView {connection} bind:editing={connecting} onchange={load} />
    </main>
  {:else if view === "settings"}
    <main class="scroll"><SettingsView /></main>
  {:else if day && view === "week"}
    <SunBand {day} {nowMinutes} week onselect={select} onstep={step} onweek={() => (view = "day")} />
    <main class="scroll flush">
      <WeekList {day} onselect={select} onopen={desk.openEvent} />
    </main>
  {:else if day && unread}
    <SunBand {day} {nowMinutes} unread onselect={select} onstep={step} onweek={() => (view = "week")} />
    <main class="scroll">
      <p class="unread">
        {connection?.problem ? "Deine Termine konnten noch nicht geladen werden." : "Deine Termine werden geladen …"}
        {#if connection?.problem}<button onclick={() => open("connections")}>Verbindungen</button>{/if}
      </p>
    </main>
  {:else if day && zoom === "m"}
    <MonthBand
      {day}
      shown={shownMonth}
      onpick={(d) => ((selected = d), void load())}
      onopen={openDay}
      onstep={stepMonth}
    />
    <main class="scroll flush">
      <MonthPreps {day} ontoggle={desk.toggle} onprep={desk.openPrep} />
      <WeekList {day} onselect={openDay} onopen={desk.openEvent} />
    </main>
  {:else if day}
    {#if zoom === "w"}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div ondblclick={(e) => (e.target as Element).closest(".cell") && setZoom("t")}>
        <SunBand {day} {nowMinutes} onselect={select} onstep={step} onweek={() => (view = "week")} />
      </div>
    {/if}
    <div class="stage" data-phase={zoom === "t" ? phase : undefined}>
      {#if zoom === "t"}
        <PhaseBand {day} {phase} onphase={(p) => (phase = p)} onstep={stepPhase} />
      {/if}
      <main class="scroll flush">
        {#if startQuestion}<div class="ask"><StartCard onanswer={onstart} /></div>{/if}
        {#if day.source === "example" && !exampleDismissed}
          <div class="ask">
            <ExampleCard onconnect={() => open("connections")} ondismiss={dismissExample} />
          </div>
        {/if}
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
          onconnect={() => open("connections")}
          phase={zoom === "t" ? phase : null}
        />
      </main>
    </div>
  {:else if error}
    <p class="empty">{error}</p>
  {/if}

  {#if day}
    <DeskLayer
      {desk}
      today={day.today}
      onshow={(date) => {
        if (date !== day?.date) selected = date;
      }}
      onchanged={load}
    />
  {/if}

  <footer class="foot sx-chrome">
    <button class="link" title="Verbindungen" onclick={() => open("connections")}>
      <i class="dot" class:ok={!!connection?.readAt && !connection.problem} class:bad={!!connection?.problem}
      ></i>{connectionShort(connection, day?.today)}
    </button>
    <span class="hint">
      {view === "day"
        ? zoom === "w"
          ? "←/→ Tag · ↑/↓ Termin · Leertaste Chip · Strg+F Suche · P Planer · N neu"
          : `←/→ ${zoom === "t" ? "Tageszeit" : "Monat"} · Bild ↑/↓ Woche · Esc zurück`
        : view === "week"
          ? "←/→ Woche · W oder Esc zurück zum Tag"
          : view === "search"
            ? "↑/↓ Treffer · Enter öffnen · Esc zurück"
            : "Esc zurück"}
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
    border: 1px solid var(--sx-line);
    box-sizing: border-box;
  }
  .storage-warn {
    padding: 8px 14px;
    font-size: 13px;
    color: var(--sx-danger);
    background: color-mix(in srgb, var(--sx-danger) 10%, var(--sx-bg));
    border-bottom: 1px solid color-mix(in srgb, var(--sx-danger) 25%, var(--sx-line));
  }
  .head {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 52px;
    padding: 4px 10px 4px 8px;
    border-bottom: 1px solid var(--sx-line);
  }
  .head-day {
    position: relative;
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-width: 0;
  }
  .date {
    display: flex;
    align-items: baseline;
    gap: 6px;
    padding: 6px 10px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    font-size: 17px;
    white-space: nowrap;
    cursor: pointer;
  }
  .date strong {
    font-weight: 700;
  }
  .date:hover,
  .date.on {
    background: var(--sx-hover);
  }
  .arrow {
    align-self: center;
    width: 11px;
    height: 8px;
    fill: none;
    stroke: var(--sx-accent-ink);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .to-today {
    padding: 4px 10px;
    border: 1px solid var(--sx-line);
    background: none;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-accent-ink);
    cursor: pointer;
  }
  .to-today:hover {
    background: var(--sx-accent-soft);
    border-color: transparent;
  }
  .view-title {
    margin-left: auto;
    font-size: 20px;
    font-weight: 300;
  }
  .menu-btn {
    flex: none;
    width: 32px;
    height: 32px;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .menu-btn:hover,
  .menu-btn.on {
    background: var(--sx-hover);
  }
  .menu-btn svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke: var(--sx-ink-2);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .menu-btn.pin svg {
    width: 16px;
    height: 16px;
  }
  .menu-btn.pin.on svg {
    stroke: var(--sx-accent-ink);
    fill: var(--sx-accent-soft);
  }
  .menu {
    position: absolute;
    right: 8px;
    top: calc(100% - 4px);
    z-index: 10;
    min-width: 240px;
    display: flex;
    flex-direction: column;
    padding: 4px;
    background: var(--sx-overlay, var(--sx-raised));
    border: 1px solid var(--sx-overlay-line, var(--sx-line));
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
  }
  .menu button {
    white-space: nowrap;
    display: flex;
    justify-content: space-between;
    gap: 16px;
    padding: 8px 10px;
    border: 0;
    background: none;
    text-align: left;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .menu button:hover {
    background: var(--sx-overlay-hover, var(--sx-hover));
  }
  .menu .meta {
    color: var(--sx-ink-3);
    font-size: 12px;
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .ask {
    padding: 12px 16px 0;
  }
  .flush {
    padding: 0;
  }
  .stage {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  /* Zoom level T: the list stands in the light of its part of the day. */
  .stage[data-phase] {
    --sx-bg: var(--dl-ph-canvas);
    --sx-raised: var(--dl-ph-card);
    --sx-field: var(--dl-ph-card);
    --sx-overlay: var(--dl-ph-card);
    --sx-line: var(--dl-ph-card-border);
    --sx-line-strong: var(--dl-ph-ink-3);
    --sx-hover: color-mix(in srgb, var(--dl-ph-ink) 8%, transparent);
    --sx-ink: var(--dl-ph-ink);
    --sx-ink-2: var(--dl-ph-ink-2);
    --sx-ink-3: var(--dl-ph-ink-3);
    --sx-accent: var(--dl-ph-accent);
    --sx-accent-ink: var(--dl-ph-accent);
    --sx-accent-soft: var(--dl-ph-accent-soft);
    background: var(--sx-bg);
    color: var(--sx-ink);
  }
  .empty {
    margin: 4px 0;
    color: var(--sx-ink-3);
  }
  .foot {
    display: flex;
    justify-content: space-between;
    padding: 6px 12px;
    font-size: 11.5px;
    color: var(--sx-ink-2);
    border-top: 1px solid var(--sx-line);
  }
  .foot .link {
    border: 0;
    background: none;
    padding: 0;
    cursor: pointer;
  }
  .foot .link:hover {
    color: var(--sx-ink);
    text-decoration: underline;
  }
  .unread {
    margin: 0;
    color: var(--sx-ink-2);
  }
  .unread button {
    border: 0;
    background: none;
    padding: 0 4px;
    color: var(--sx-accent-ink);
    font-weight: 600;
    cursor: pointer;
  }
  .foot .dot {
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    margin-right: 6px;
    background: var(--sx-ink-3);
  }
  .foot .dot.ok {
    background: var(--sx-accent);
  }
  .foot .dot.bad {
    background: var(--sx-danger);
  }
  .hint {
    color: var(--sx-ink-3);
  }
  .tray-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    background: var(--sx-raised);
  }
  .tray-kicker {
    font-size: 11px;
    font-weight: 700;
    color: var(--sx-ink-2);
  }
  .tray-title {
    font-weight: 600;
  }
  .tray-card p {
    margin: 0;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .tray-row {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 4px;
  }
  .tray-row button {
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    cursor: pointer;
  }
  .tray-row .tray-take {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .tray-row button:hover {
    background: var(--sx-hover);
  }
</style>
