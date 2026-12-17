<script lang="ts">
  // The popover: one column (app-beschreibung.md §2, §7). Head with the logo and the day picker, the
  // sun band, then *Heute* and *Voraus*; a status bar at the foot. The logo opens the search; there it
  // turns into the way back. Esc goes back, and on the main view hides the popover.
  import { onMount } from "svelte";
  import { getDay, hidePopover, intendPreparation, onShown, togglePreparation } from "./lib/backend";
  import type { Day } from "./lib/types";
  import { dayName, hint, shortDate } from "./lib/words";
  import Logo from "./lib/ui/Logo.svelte";
  import DayBar from "./lib/ui/DayBar.svelte";
  import SunBand from "./lib/ui/SunBand.svelte";
  import WeekSun from "./lib/ui/WeekSun.svelte";
  import PrepRow from "./lib/ui/PrepRow.svelte";

  let day = $state<Day | null>(null);
  let selected = $state<string | undefined>(undefined);
  // `#search` opens the search at once (browser preview, screenshots).
  let view = $state<"day" | "week" | "search">(
    location.hash === "#search" ? "search" : location.hash === "#week" ? "week" : "day",
  );
  let query = $state("");
  let error = $state("");
  let nowMinutes = $state(minutesNow());

  function minutesNow(): number {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  async function load(): Promise<void> {
    try {
      day = await getDay(selected);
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

  function onkey(e: KeyboardEvent): void {
    if (e.key !== "Escape") return;
    if (view !== "day") view = "day";
    else void hidePopover();
  }

  onMount(() => {
    void load();
    void onShown(() => {
      // Each time the popover opens: today, fresh.
      selected = undefined;
      view = "day";
      nowMinutes = minutesNow();
      void load();
    });
    const timer = setInterval(() => (nowMinutes = minutesNow()), 60_000);
    return () => clearInterval(timer);
  });

  const viewedName = $derived(day ? dayName(day.date, day.today) : "");
</script>

<svelte:window onkeydown={onkey} />

<div class="shell">
  <header class="head sx-chrome">
    {#if view !== "search"}
      <Logo label="Suchen" onclick={() => (view = "search")} />
      {#if day}<DayBar
          {day}
          week={view === "week"}
          onselect={select}
          onstep={step}
          onweek={() => (view = view === "week" ? "day" : "week")}
        />{/if}
    {:else}
      <Logo back label="Zurück zum Tag" onclick={() => (view = "day")} />
      <span class="view-title">Suche</span>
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
  {:else if day && view === "week"}
    <main class="scroll flush">
      <WeekSun {day} {nowMinutes} onselect={select} />
    </main>
  {:else if day}
    <SunBand {day} {nowMinutes} />
    <main class="scroll">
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
          </article>
        {:else}
          <p class="empty">Danach liegen keine weiteren Schatten an.</p>
        {/each}
      </section>
    </main>
  {:else if error}
    <p class="empty">{error}</p>
  {/if}

  <footer class="foot sx-chrome">
    <span><i class="dot"></i>Beispieldaten</span>
    <span class="hint">{view === "day" ? "Klick auf KW: Woche · Esc schließt" : "Esc zurück"}</span>
  </footer>
</div>

<style>
  .shell {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--sx-bg);
    border: 1px solid var(--sx-line);
    box-sizing: border-box;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    min-height: 52px;
    padding: 4px 10px 4px 8px;
    border-bottom: 1px solid var(--sx-line);
  }
  .view-title {
    font-size: 20px;
    font-weight: 300;
    margin-right: 8px;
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
  .foot .dot {
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    margin-right: 6px;
    background: var(--sx-ink-3);
  }
  .hint {
    color: var(--sx-ink-3);
  }
</style>
