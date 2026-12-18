<script lang="ts">
  // The day picker in the head (app-beschreibung.md §2, Kopfzeile): the calendar week and seven days
  // as plain text, no background, no tiles; under each a thin sun line (length = free time) and a dot
  // while shadow lies on the day. The chosen day is only set bolder.
  import type { Day } from "../types";
  import { dayOfMonth, weekday } from "../words";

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
    onstep: (date: string) => void;
    onweek: () => void;
  } = $props();

  function shift(date: string, days: number): string {
    const [y, m, d] = date.split("-").map(Number);
    const t = new Date(y, m - 1, d + days);
    return `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, "0")}-${String(t.getDate()).padStart(2, "0")}`;
  }
</script>

<nav class="days" aria-label="Tage der Woche">
  <button
    class="step"
    title="Vorige Woche"
    aria-label="Vorige Woche"
    onclick={() => onstep(shift(day.week[0].date, -7))}
  >
    ‹
  </button>
  <button
    class="kw"
    class:on={week}
    aria-pressed={week}
    title={week ? "Zurück zum Tag" : "Ganze Woche ansehen"}
    onclick={onweek}
  >
    KW {day.weekNumber}
  </button>
  {#each day.week as d (d.date)}
    <button
      class="day"
      class:selected={!week && d.date === day.date}
      class:today={d.date === day.today}
      class:past={d.date < day.today}
      onclick={() => onselect(d.date)}
      aria-current={d.date === day.date ? "date" : undefined}
    >
      <span class="wd">
        {weekday(d.date)}{#if d.open > 0}<i class="dot" aria-label="Schatten"></i>{/if}
      </span>
      <span class="num">{dayOfMonth(d.date)}</span>
      <span class="sun" style:width={`${Math.max(25, d.sun.freePercent)}%`}></span>
    </button>
  {/each}
  <button
    class="step"
    title="Nächste Woche"
    aria-label="Nächste Woche"
    onclick={() => onstep(shift(day.week[0].date, 7))}
  >
    ›
  </button>
</nav>

<style>
  .days {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .kw {
    font-size: 11px;
    font-weight: 600;
    color: var(--sx-ink-2);
    margin: 0 4px 0 0;
    padding: 4px 6px;
    border: 0;
    border-bottom: 2px solid transparent;
    background: none;
    cursor: pointer;
    border-radius: var(--sx-radius-s) var(--sx-radius-s) 0 0;
  }
  .kw:hover {
    background: var(--sx-hover);
  }
  .kw.on {
    color: var(--sx-ink);
    border-bottom-color: var(--sx-accent);
  }
  .step {
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    font-size: 16px;
    padding: 2px 4px;
    border-radius: var(--sx-radius-s);
    cursor: pointer;
  }
  .step:hover {
    color: var(--sx-ink);
    background: var(--sx-hover);
  }
  .day {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    min-width: 30px;
    padding: 2px 2px 3px;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    cursor: pointer;
    border-radius: var(--sx-radius-s);
  }
  .day:hover {
    background: var(--sx-hover);
  }
  .wd {
    font-size: 10px;
    position: relative;
  }
  .num {
    font-size: 13px;
  }
  .past {
    color: var(--sx-ink-3);
  }
  .today .num {
    color: var(--sx-accent-ink);
  }
  .selected {
    color: var(--sx-ink);
    font-weight: 700;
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
    position: absolute;
    top: 0;
    right: -6px;
    width: 4px;
    height: 4px;
    border-radius: 50%;
    background: var(--dl-shadow);
  }
</style>
