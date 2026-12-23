<script lang="ts">
  // The top of zoom level M, as on the phone (ZoomViews.kt, MonthTopBand): the weeks of a month with
  // a sun line under each day. A click on a day chooses its week, a double click opens the day.
  import { getMonth, reach } from "../backend";
  import type { Day, DayChoice } from "../types";
  import { dayOfMonth, longDay, month, shift, shiftMonth, weekend, weekNumber } from "../words";

  let {
    day,
    shown,
    onpick,
    onopen,
    onstep,
  }: {
    day: Day;
    /** The first of the month shown. */
    shown: string;
    onpick: (date: string) => void;
    onopen: (date: string) => void;
    /** A month earlier (-1) or later (1). */
    onstep: (by: number) => void;
  } = $props();

  let choices = $state<Record<string, DayChoice>>({});

  $effect(() => {
    const m = shown;
    // read again when the day is (the events may have changed)
    void day;
    void reach(m);
    void Promise.all([-1, 0, 1].map((by) => getMonth(shiftMonth(m, by)))).then((all) => {
      if (m === shown) choices = Object.fromEntries(all.flat().map((d) => [d.date, d]));
    });
  });

  /** The Mondays of the weeks that touch the month: four to six. */
  const weeks = $derived.by(() => {
    const [y, m] = shown.split("-").map(Number);
    const first = shift(shown, -((new Date(y, m - 1, 1).getDay() + 6) % 7));
    return Array.from({ length: 6 }, (_, i) => shift(first, i * 7)).filter(
      (monday) => monday.slice(0, 7) === shown.slice(0, 7) || shift(monday, 6).slice(0, 7) === shown.slice(0, 7),
    );
  });
  const inWeek = $derived(Object.fromEntries(day.week.map((d) => [d.date, d])));

  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    if (e.ctrlKey) return;
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 4) return;
    e.preventDefault();
    const now = performance.now();
    if (now < wheelUntil) return;
    wheelUntil = now + 300;
    onstep(delta > 0 ? 1 : -1);
  }
</script>

<section class="band" {onwheel}>
  <div class="top">
    <button class="turn" aria-label="Voriger Monat" title="Voriger Monat (←)" onclick={() => onstep(-1)}>‹</button>
    <strong>{month(shown)}</strong>
    <button class="turn" aria-label="Nächster Monat" title="Nächster Monat (→)" onclick={() => onstep(1)}>›</button>
  </div>
  <div class="week wds">
    <span class="kw">KW</span>
    {#each ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"] as w, i (w)}<span class="wd" class:weekend={i > 4}>
        {w}
      </span>{/each}
  </div>
  {#each weeks as monday (monday)}
    <div class="week" class:on={!!inWeek[monday]}>
      <span class="kw">{weekNumber(monday)}</span>
      {#each Array.from({ length: 7 }, (_, i) => shift(monday, i)) as date (date)}
        {@const known = inWeek[date]}
        {@const past = date < day.today}
        {@const percent = known?.sun.freePercent ?? choices[date]?.freePercent ?? 100}
        <button
          class="day"
          class:out={date.slice(0, 7) !== shown.slice(0, 7)}
          class:past
          class:today={date === day.today}
          class:chosen={date === day.date}
          class:weekend={weekend(date)}
          title={longDay(date, day.today) + (known?.free ? ", frei" : "")}
          onclick={() => onpick(date)}
          ondblclick={() => onopen(date)}
        >
          <span class="num">{dayOfMonth(date)}</span>
          <span class="line"><span class="sun" style:width={`${Math.min(100, Math.max(20, percent))}%`}></span></span>
          {#if known && known.open > 0 && !past}<i class="dot"></i>{:else if known?.free}<i class="dot free"></i>{/if}
        </button>
      {/each}
    </div>
  {/each}
</section>

<style>
  .band {
    padding: 6px 12px 8px;
    background: var(--dl-band);
    border-bottom: 1px solid var(--sx-line);
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .turn {
    width: 32px;
    height: 28px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    color: var(--sx-ink-2);
    font-size: 20px;
    cursor: pointer;
  }
  .turn:hover {
    background: var(--sx-hover);
  }
  .week {
    display: flex;
    align-items: stretch;
    padding: 0 4px;
    border: 1px solid transparent;
    border-radius: var(--sx-radius-l);
  }
  .week.on {
    background: var(--sx-bg);
    border-color: var(--sx-line);
    box-shadow: inset 3px 0 0 var(--sx-accent);
  }
  .kw {
    width: 24px;
    flex: none;
    align-self: center;
    text-align: center;
    font-size: 10px;
    color: var(--sx-ink-3);
  }
  .wd {
    flex: 1;
    text-align: center;
    font-size: 10px;
    color: var(--sx-ink-3);
  }
  .wd.weekend {
    color: var(--sx-accent-ink);
    text-transform: uppercase;
  }
  .day {
    position: relative;
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
    padding: 4px 0;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .day:hover {
    background: var(--sx-hover);
  }
  .day.chosen {
    background: var(--sx-accent-soft);
  }
  .num {
    font-size: 12px;
    font-weight: 500;
  }
  .today .num {
    font-weight: 700;
  }
  .weekend .num,
  .today .num {
    color: var(--sx-accent-ink);
  }
  .past:not(.today) {
    opacity: 0.55;
  }
  .day.out {
    opacity: 0.36;
  }
  .line {
    width: 56%;
    height: 3px;
    display: flex;
    justify-content: center;
  }
  .sun {
    border-radius: 999px;
    background: linear-gradient(90deg, var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
  }
  .past .sun {
    background: var(--sx-line-strong);
  }
  .dot {
    position: absolute;
    top: 3px;
    right: 8px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--dl-shadow);
  }
  .dot.free {
    background: var(--dl-free);
  }
</style>
