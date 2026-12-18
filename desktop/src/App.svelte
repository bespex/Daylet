<script lang="ts">
  // The popover: one column (app-beschreibung.md §2, §7). Head with the logo and the day picker, the
  // sun band, then *Heute* and *Voraus*; a status bar at the foot. The logo opens the search; there it
  // turns into the way back. The menu holds three pages (§8): Verbindungen, Einstellungen, Typen &
  // Katalog. Esc closes the menu, goes back, and on the main view hides the popover.
  import { onMount } from "svelte";
  import {
    acceptSuggestion,
    addPreparation,
    dismissSuggestion,
    getConnection,
    getDay,
    hidePopover,
    intendPreparation,
    learnType,
    onEventsChanged,
    onShown,
    togglePreparation,
  } from "./lib/backend";
  import type { Connection, Day } from "./lib/types";
  import { connectionShort, dayName, hint, shortDate } from "./lib/words";
  import Logo from "./lib/ui/Logo.svelte";
  import DayBar from "./lib/ui/DayBar.svelte";
  import SunBand from "./lib/ui/SunBand.svelte";
  import WeekList from "./lib/ui/WeekList.svelte";
  import PrepRow from "./lib/ui/PrepRow.svelte";
  import SuggestionCard from "./lib/ui/SuggestionCard.svelte";
  import ConnectionsView from "./lib/ui/ConnectionsView.svelte";
  import TypesView from "./lib/ui/TypesView.svelte";

  type View = "day" | "week" | "search" | "connections" | "settings" | "types";
  const PAGES: Record<string, string> = {
    search: "Suche",
    connections: "Verbindungen",
    settings: "Einstellungen",
    types: "Typen & Katalog",
  };

  let day = $state<Day | null>(null);
  let connection = $state<Connection | null>(null);
  /** The account's form holds something: stay there when the popover is shown again. */
  let connecting = $state(false);
  let selected = $state<string | undefined>(undefined);
  // `#search`, `#week`, `#types` … open that view at once (browser preview, screenshots).
  const start = location.hash.slice(1);
  let view = $state<View>(start === "week" || start in PAGES ? (start as View) : "day");
  let menuOpen = $state(false);
  let toast = $state<{ text: string; undo?: () => void } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let adding = $state<string | null>(null);
  let draft = $state("");
  let query = $state("");
  let error = $state("");
  let nowMinutes = $state(minutesNow());

  function minutesNow(): number {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  async function load(): Promise<void> {
    try {
      [day, connection] = await Promise.all([getDay(selected), getConnection()]);
      error = "";
    } catch (e) {
      error = String(e);
    }
  }

  /** Another week: the same weekday there, the view stays (day or week). */
  function step(date: string): void {
    const offset = day ? day.week.findIndex((d) => d.date === day!.date) : 0;
    const [y, m, d] = date.split("-").map(Number);
    const t = new Date(y, m - 1, d + Math.max(0, offset));
    selected = `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, "0")}-${String(t.getDate()).padStart(2, "0")}`;
    void load();
  }

  function select(date: string): void {
    selected = date;
    if (view === "week") view = "day";
    void load();
  }

  async function toggle(id: string): Promise<void> {
    await togglePreparation(id);
    await load();
  }

  async function intend(id: string, date: string | null): Promise<void> {
    await intendPreparation(id, date);
    await load();
  }

  function show(text: string, undo?: () => void): void {
    toast = { text, undo };
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 4000);
  }

  function open(v: View): void {
    view = v;
    menuOpen = false;
    toast = null;
  }

  async function accept(chosen: number[]): Promise<void> {
    const s = day?.suggestion;
    if (!s) return;
    await acceptSuggestion(s.uid, s.date, chosen);
    await load();
    show("Übernommen.");
  }

  async function dismiss(): Promise<void> {
    const s = day?.suggestion;
    if (!s) return;
    await dismissSuggestion(s.uid, s.date, true);
    await load();
    show("Vorschlag ausgeblendet", async () => {
      await dismissSuggestion(s.uid, s.date, false);
      toast = null;
      await load();
    });
  }

  async function add(uid: string, date: string, e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const title = draft.trim();
    if (!title) return;
    await addPreparation(uid, date, title);
    draft = "";
    adding = null;
    await load();
  }

  async function learn(uid: string, date: string, title: string): Promise<void> {
    await learnType(uid, date);
    await load();
    show(`Als Typ „${title}“ gemerkt.`);
  }

  function onkey(e: KeyboardEvent): void {
    if (e.key !== "Escape") return;
    if (menuOpen) menuOpen = false;
    else if (adding) adding = null;
    else if (view !== "day") view = "day";
    else void hidePopover();
  }

  onMount(() => {
    void load();
    void onEventsChanged(() => void load());
    void onShown(() => {
      // Each time the popover opens: today, fresh.
      if (!(view === "connections" && connecting)) {
        selected = undefined;
        view = "day";
        menuOpen = false;
      }
      nowMinutes = minutesNow();
      void load();
    });
    const timer = setInterval(() => (nowMinutes = minutesNow()), 60_000);
    return () => clearInterval(timer);
  });

  /** An account, but nothing of it yet: an empty day would look like a free one. */
  const unread = $derived(!!connection?.address && !connection.readAt);
  const viewedName = $derived(day ? dayName(day.date, day.today) : "");
</script>

<svelte:window onkeydown={onkey} />

<div class="shell">
  <header class="head sx-chrome">
    {#if view === "day" || view === "week"}
      <Logo label="Suchen" onclick={() => open("search")} />
      {#if day}<DayBar
          {day}
          week={view === "week"}
          onselect={select}
          onstep={step}
          onweek={() => (view = view === "week" ? "day" : "week")}
        />{/if}
    {:else}
      <Logo back label="Zurück zum Tag" onclick={() => open("day")} />
      <span class="view-title">{PAGES[view]}</span>
    {/if}
    <button
      class="menu-btn"
      class:on={menuOpen}
      aria-label="Menü"
      aria-expanded={menuOpen}
      onclick={() => (menuOpen = !menuOpen)}
    >
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16" /></svg>
    </button>
    {#if menuOpen}
      <div class="menu" role="menu">
        <button role="menuitem" onclick={() => open("connections")}>
          Verbindungen<span class="meta">Kalender, Kontakte</span>
        </button>
        <button role="menuitem" onclick={() => open("settings")}>
          Einstellungen<span class="meta">Darstellung, Start</span>
        </button>
        <button role="menuitem" onclick={() => open("types")}>
          Typen &amp; Katalog<span class="meta">Vorbereitungen je Art</span>
        </button>
      </div>
    {/if}
  </header>

  {#if view === "search"}
    <main class="scroll">
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="search"
        type="search"
        placeholder="Vorbereitungen, Termine oder Typen suchen …"
        bind:value={query}
        autofocus
      />
      <p class="empty">Die Suche kommt mit dem nächsten Schritt im Kern.</p>
    </main>
  {:else if view === "types"}
    <main class="scroll"><TypesView /></main>
  {:else if view === "connections"}
    <main class="scroll">
      <ConnectionsView {connection} bind:editing={connecting} onchange={load} />
    </main>
  {:else if view === "settings"}
    <main class="scroll">
      <section class="page">
        <h2 class="zone"><span>Darstellung und Start</span><span class="scope">nur hier</span></h2>
        <p class="empty">Farbthema und Autostart folgen. Bis dahin: das Kit-Thema „Düne“.</p>
        <h2 class="zone"><span>Anzeige</span><span class="scope shared">alle Geräte</span></h2>
        <p>Sonne zählt von 7 bis 22 Uhr.</p>
      </section>
    </main>
  {:else if day && view === "week"}
    <main class="scroll flush">
      <WeekList {day} onselect={select} />
    </main>
  {:else if day && unread}
    <main class="scroll">
      <p class="unread">
        {connection?.problem ? "Deine Termine konnten noch nicht geladen werden." : "Deine Termine werden geladen …"}
        {#if connection?.problem}<button onclick={() => open("connections")}>Verbindungen</button>{/if}
      </p>
    </main>
  {:else if day}
    <SunBand {day} {nowMinutes} />
    <main class="scroll">
      {#if day.suggestion}
        <SuggestionCard suggestion={day.suggestion} onaccept={accept} ondismiss={dismiss} />
      {/if}
      <section>
        {#if day.agenda.length}
          <ul class="agenda">
            {#each day.agenda as a, i (i)}
              <li class:past={a.past}>
                <span class="time">{a.slot ? a.slot.start : "ganztägig"}</span>
                <span>{a.title}</span>
              </li>
            {/each}
          </ul>
        {/if}
        {#each day.due as p (p.id)}
          <PrepRow
            title={p.title}
            done={p.done}
            note={p.eventDate === day.date ? p.event : `${p.event} (${shortDate(p.eventDate)})`}
            down={p.intended && p.eventDate !== day.date && !p.done}
            ontoggle={() => toggle(p.id)}
            ondown={() => intend(p.id, null)}
          />
        {:else}
          <p class="empty">Keine Vorbereitungen für {day.date === day.today ? "heute" : "diesen Tag"}.</p>
        {/each}
      </section>

      <section>
        <h2 class="zone"><span>Voraus</span><span class="meta">{day.ahead.length || "nichts weiter"}</span></h2>
        {#each day.ahead as g (g.title + g.date)}
          <article class="group" class:clear={g.open === 0}>
            <div class="group-head">
              <button class="group-title" onclick={() => select(g.date)} title="Zu diesem Tag">{g.title}</button>
              <span class="when">{shortDate(g.date)}{g.slot ? ` · ${g.slot.start}` : ""}</span>
              <span class="count">{g.open || "✓"}</span>
              <button
                class="plus"
                title="Vorbereitung hinzufügen"
                aria-label={`Vorbereitung für ${g.title} hinzufügen`}
                onclick={() => {
                  adding = adding === g.uid ? null : g.uid;
                  draft = "";
                }}
              >
                +
              </button>
            </div>
            {#each g.preparations as p (p.id)}
              <PrepRow
                title={p.title}
                done={p.done}
                note={hint(p.hint, day.date, day.today)}
                up={p.hint.kind === "dueOnDay" || (p.hint.kind === "intended" && p.hint.date === day.date)
                  ? ""
                  : viewedName}
                ontoggle={() => toggle(p.id)}
                onup={() => day && intend(p.id, day.date)}
              />
            {/each}
            {#if adding === g.uid}
              <form class="inline-add" onsubmit={(e) => add(g.uid, g.date, e)}>
                <!-- svelte-ignore a11y_autofocus -->
                <input placeholder="Neue Vorbereitung …" bind:value={draft} autofocus />
                <button type="submit" class="small-fill">Dazu</button>
              </form>
            {/if}
            {#if g.learn && g.preparations.length > 0}
              <div class="learn">
                <span>Für jeden „{g.title}“ merken?</span>
                <button class="small-fill" onclick={() => learn(g.uid, g.date, g.title)}>Als Typ merken</button>
              </div>
            {/if}
          </article>
        {:else}
          <p class="empty">Danach liegen keine weiteren Schatten an.</p>
        {/each}
      </section>
    </main>
  {:else if error}
    <p class="empty">{error}</p>
  {/if}

  {#if toast}
    <div class="toast" role="status">
      <span>{toast.text}</span>
      {#if toast.undo}<button onclick={toast.undo}>Rückgängig</button>{/if}
    </div>
  {/if}

  <footer class="foot sx-chrome">
    <button class="link" title="Verbindungen" onclick={() => open("connections")}>
      <i class="dot" class:ok={!!connection?.readAt && !connection.problem} class:bad={!!connection?.problem}
      ></i>{connectionShort(connection)}
    </button>
    <span class="hint">{view === "day" ? "Klick auf KW: Woche · Esc schließt" : "Esc zurück"}</span>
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
  .page p {
    margin: 0 0 16px;
  }
  .scope {
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0;
    text-transform: none;
    padding: 1px 7px;
    border-radius: 999px;
    color: var(--sx-ink-3);
    border: 1px solid var(--sx-line);
  }
  .scope.shared {
    color: var(--sx-accent-ink);
    background: var(--sx-accent-soft);
    border-color: transparent;
  }
  .plus {
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    font-size: 15px;
    line-height: 1;
    padding: 2px 6px;
    border-radius: var(--sx-radius-s);
    cursor: pointer;
  }
  .plus:hover {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
  }
  .inline-add {
    display: flex;
    gap: 6px;
    margin-top: 4px;
  }
  .inline-add input {
    flex: 1;
    padding: 5px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
  }
  .small-fill {
    border: 0;
    padding: 4px 10px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font-weight: 600;
    font-size: 12px;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .learn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 6px;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .toast {
    position: absolute;
    left: 50%;
    bottom: 40px;
    transform: translateX(-50%);
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 8px 14px;
    border-radius: var(--sx-radius-l);
    background: var(--sx-inv, var(--sx-ink));
    color: var(--sx-on-inv, var(--sx-bg));
    box-shadow: var(--sx-shadow-2);
    white-space: nowrap;
  }
  .toast button {
    border: 0;
    background: none;
    color: var(--sx-accent-inv, var(--sx-accent));
    font-weight: 700;
    cursor: pointer;
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 12px 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 18px;
  }
  .flush {
    padding: 0;
  }
  .agenda {
    list-style: none;
    margin: 0 0 8px;
    padding: 0;
  }
  .agenda li {
    display: flex;
    gap: 12px;
    padding: 3px 0;
  }
  .agenda .past {
    color: var(--sx-ink-3);
  }
  .time {
    width: 64px;
    flex: none;
    color: var(--sx-ink-2);
    font-variant-numeric: tabular-nums;
  }
  .past .time {
    color: var(--sx-ink-3);
  }
  .zone {
    display: flex;
    justify-content: space-between;
    margin: 0 0 6px;
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .zone .meta {
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
  }
  .group {
    border-left: 3px solid var(--dl-shadow);
    padding: 4px 0 6px 12px;
    margin-bottom: 10px;
  }
  .group.clear {
    border-left-color: var(--sx-accent);
  }
  .group-head {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .group-title {
    border: 0;
    background: none;
    padding: 0;
    font-weight: 600;
    cursor: pointer;
  }
  .group-title:hover {
    text-decoration: underline;
  }
  .when {
    color: var(--sx-ink-2);
    font-size: 12px;
  }
  .count {
    margin-left: auto;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .clear .count {
    color: var(--sx-accent-ink);
  }
  .search {
    width: 100%;
    box-sizing: border-box;
    padding: 8px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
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
</style>
