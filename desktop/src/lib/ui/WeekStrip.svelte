<script lang="ts">
  // The week in the sun band, as on the phone (app-beschreibung.md §2, Kopfzeile): the calendar week
  // and seven days, each with a sun line as long as its free time and a dot while shadow lies on it.
  // The chosen day stands out on the ground of the page. Large arrows at both ends turn the week; so
  // does the mouse wheel anywhere on the band (SunBand). A click on the week opens the week list.
  import type { Day } from "../types";
  import { dayOfMonth, longDay, weekRange, weekday, weekend } from "../words";

  let {
    day,
    week = false,
    onselect,
    onstep,
    onweek,
  }: {
    day: Day;
    week?: boolean;
    onselect: (date: string) => void;
    /** The same weekday a week earlier (-7) or later (7). */
    onstep: (days: number) => void;
    onweek: () => void;
  } = $props();

  const range = $derived(weekRange(day.week[0].date, day.week[6].date));
</script>

<nav class="strip" aria-label="Woche">
  <button class="turn" title="Vorige Woche (Bild ↑)" aria-label="Vorige Woche" onclick={() => onstep(-7)}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
  </button>
  <button
    class="kw"
    class:on={week}
    aria-pressed={week}
    title={week ? `Zurück zum Tag (W)` : `Ganze Woche ansehen, ${range} (W)`}
    onclick={onweek}
  >
    KW {day.weekNumber}
  </button>
  {#each day.week as d (d.date)}
    <button
      class="cell"
      class:selected={!week && d.date === day.date}
      class:today={d.date === day.today}
      class:past={d.date < day.today}
      class:weekend={weekend(d.date)}
      class:free={d.free}
      class:free-begins={d.freeBegins}
      class:free-ends={d.freeEnds}
      title={longDay(d.date, day.today) + (d.free ? ", frei" : "")}
      aria-current={d.date === day.date ? "date" : undefined}
      onclick={() => onselect(d.date)}
    >
      <span class="wd">{weekday(d.date)}</span>
      <span class="num">{dayOfMonth(d.date)}</span>
      <span class="line">
        <span class="sun" style:width={`${Math.min(100, Math.max(25, d.sun.freePercent))}%`}></span>
      </span>
      <i class="dot" class:on={d.open > 0 && d.date >= day.today} aria-label={d.open > 0 ? "Schatten" : undefined}></i>
    </button>
  {/each}
  <button class="turn" title="Nächste Woche (Bild ↓)" aria-label="Nächste Woche" onclick={() => onstep(7)}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
  </button>
</nav>

<style>
  .strip {
    display: flex;
    align-items: stretch;
    gap: 2px;
  }
  .turn {
    flex: none;
    width: 34px;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    color: var(--sx-ink-2);
  }
  .turn:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .turn svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .cell {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 6px 0 9px;
    border: 0;
    background: none;
    color: var(--sx-ink);
    border-radius: var(--sx-radius-l);
    cursor: pointer;
  }
  /* the weekend: Saturday and Sunday in the accent and in capitals, no tint */
  .weekend .wd {
    color: var(--sx-accent-ink);
    text-transform: uppercase;
  }
  /* days off: a bracket under them, open upwards, across the gaps between the days */
  .free::after {
    content: "";
    position: absolute;
    left: -1px;
    right: -1px;
    bottom: 1px;
    height: 7px;
    border: 0 solid var(--dl-free);
    border-bottom-width: 2px;
    pointer-events: none;
  }
  .free-begins::after {
    left: 12%;
    border-left-width: 2px;
    border-bottom-left-radius: 7px;
  }
  .free-ends::after {
    right: 12%;
    border-right-width: 2px;
    border-bottom-right-radius: 7px;
  }
  .cell:hover {
    background: color-mix(in srgb, var(--sx-bg) 55%, transparent);
  }
  .cell.selected {
    background: var(--sx-bg);
    box-shadow: 0 1px 3px color-mix(in srgb, var(--sx-ink) 12%, transparent);
  }
  .wd {
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .num {
    font-size: 17px;
    font-weight: 500;
    line-height: 1.25;
  }
  .selected .num {
    font-weight: 700;
  }
  .today .wd,
  .today .num {
    color: var(--sx-accent-ink);
  }
  .past {
    color: var(--sx-ink-3);
  }
  .past .wd {
    color: var(--sx-ink-3);
  }
  .line {
    width: 72%;
    height: 3px;
    margin-top: 3px;
    display: flex;
    justify-content: center;
  }
  .sun {
    height: 3px;
    border-radius: 999px;
    background: linear-gradient(90deg, var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
    box-shadow: 0 0 4px var(--dl-glow);
  }
  .past .sun {
    background: var(--sx-line-strong);
    box-shadow: none;
  }
  .dot {
    width: 4px;
    height: 4px;
    margin-top: 3px;
    border-radius: 50%;
  }
  .dot.on {
    background: var(--dl-shadow);
  }
  /* the week is no day: a small outlined button on one line, set apart from the seven columns */
  .kw {
    flex: none;
    align-self: center;
    margin: 0 10px 0 2px;
    padding: 4px 9px;
    border: 1px solid var(--sx-line-strong);
    border-radius: 999px;
    background: none;
    color: var(--sx-ink-2);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
  }
  .kw:hover {
    background: color-mix(in srgb, var(--sx-bg) 55%, transparent);
    color: var(--sx-ink);
  }
  .kw.on {
    background: var(--sx-bg);
    border-color: var(--sx-accent);
    color: var(--sx-ink);
    font-weight: 700;
  }
</style>
