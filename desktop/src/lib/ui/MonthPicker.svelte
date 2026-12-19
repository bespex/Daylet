<script lang="ts">
  // Choosing any day (benutzerfuehrung.md §9), opened from the date in the head: the month with a
  // sun line under each day as long as its free time. ‹ ›, the mouse wheel or ←/→ turn the month; a
  // click on "Januar 2027" shows the months of the year. *Heute* leads back. A choice, not a view of
  // the month: no events here.
  import { onMount } from "svelte";
  import { getMonth, reach } from "../backend";
  import type { DayChoice } from "../types";
  import { dayOfMonth, longDay, month, monthShort, shiftMonth, weekend } from "../words";

  let {
    chosen,
    today,
    onpick,
    onclose,
  }: { chosen: string; today: string; onpick: (date: string) => void; onclose: () => void } = $props();

  // the first of the month shown, from the day chosen when it opened
  // svelte-ignore state_referenced_locally
  let shown = $state(chosen.slice(0, 8) + "01");
  let years = $state(false);
  let days = $state<DayChoice[]>([]);
  let panel: HTMLElement;

  $effect(() => {
    const m = shown;
    if (years) return;
    void reach(m);
    void getMonth(m).then((d) => {
      if (m === shown) days = d;
    });
  });

  /** Empty places before the first: Monday comes first. */
  const before = $derived.by(() => {
    const [y, m] = shown.split("-").map(Number);
    return (new Date(y, m - 1, 1).getDay() + 6) % 7;
  });

  function turn(by: number): void {
    shown = shiftMonth(shown, years ? by * 12 : by);
  }

  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    e.preventDefault();
    if (Math.abs(e.deltaY) < 4 && Math.abs(e.deltaX) < 4) return;
    const now = performance.now();
    if (now < wheelUntil) return;
    wheelUntil = now + 250;
    turn((Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY) > 0 ? 1 : -1);
  }

  function onkeydown(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.stopPropagation();
      if (years) years = false;
      else onclose();
    } else if (e.key === "ArrowLeft" || e.key === "PageUp") {
      e.preventDefault();
      e.stopPropagation();
      turn(-1);
    } else if (e.key === "ArrowRight" || e.key === "PageDown") {
      e.preventDefault();
      e.stopPropagation();
      turn(1);
    }
  }

  onMount(() => {
    panel.focus();
    // a click anywhere else closes it
    const away = (e: PointerEvent) => {
      if (!panel.contains(e.target as Node) && !(e.target as Element).closest?.("[data-month-opener]")) onclose();
    };
    window.addEventListener("pointerdown", away, true);
    return () => window.removeEventListener("pointerdown", away, true);
  });

  const WEEKDAYS = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="panel" role="dialog" aria-label="Tag wählen" tabindex="0" bind:this={panel} {onkeydown} {onwheel}>
  <div class="top">
    <button class="turn" aria-label={years ? "Voriges Jahr" : "Voriger Monat"} onclick={() => turn(-1)}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-7 7 7 7" /></svg>
    </button>
    <button class="title" onclick={() => (years = !years)} title={years ? "Monat zeigen" : "Alle Monate zeigen"}>
      {years ? shown.slice(0, 4) : month(shown)}
      <svg class="arrow" class:up={years} viewBox="0 0 12 8" aria-hidden="true"><path d="M2 2l4 4 4-4" /></svg>
    </button>
    <button class="turn" aria-label={years ? "Nächstes Jahr" : "Nächster Monat"} onclick={() => turn(1)}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 5l7 7-7 7" /></svg>
    </button>
  </div>

  {#if years}
    <div class="months">
      {#each Array.from({ length: 12 }, (_, i) => i + 1) as m (m)}
        {@const first = `${shown.slice(0, 4)}-${String(m).padStart(2, "0")}-01`}
        <button
          class:on={chosen.slice(0, 7) === first.slice(0, 7)}
          class:now={today.slice(0, 7) === first.slice(0, 7)}
          onclick={() => {
            shown = first;
            years = false;
          }}
        >
          {monthShort(m)}
        </button>
      {/each}
    </div>
  {:else}
    <div class="grid">
      {#each WEEKDAYS as w, i (w)}<span class="wd" class:weekend={i > 4}>{w}</span>{/each}
      {#each Array.from({ length: before }) as _, i (i)}<span></span>{/each}
      {#each days as d (d.date)}
        <button
          class="day"
          class:selected={d.date === chosen}
          class:today={d.date === today}
          class:past={d.date < today}
          class:weekend={weekend(d.date)}
          title={longDay(d.date, today)}
          onclick={() => onpick(d.date)}
        >
          <span class="num">{dayOfMonth(d.date)}</span>
          <span class="line">
            <span class="sun" style:width={`${Math.min(100, Math.max(15, d.freePercent))}%`}></span>
          </span>
        </button>
      {/each}
    </div>
  {/if}

  <div class="foot">
    <span class="hint">Mausrad oder ←/→ blättert</span>
    <button class="quiet" onclick={() => onpick(today)}>Heute</button>
  </div>
</div>

<style>
  .panel {
    position: absolute;
    top: calc(100% + 2px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 20;
    width: 340px;
    padding: 10px 12px 8px;
    background: var(--sx-overlay, var(--sx-raised));
    border: 1px solid var(--sx-overlay-line, var(--sx-line));
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
    outline: none;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .turn {
    width: 34px;
    height: 34px;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    border-radius: 50%;
    cursor: pointer;
    color: var(--sx-ink-2);
  }
  .turn:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .turn svg {
    width: 18px;
    height: 18px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .title {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 34px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    font-size: 15px;
    font-weight: 600;
    cursor: pointer;
  }
  .title:hover {
    background: var(--sx-hover);
  }
  .arrow {
    width: 11px;
    height: 8px;
    fill: none;
    stroke: var(--sx-accent-ink);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    transition: transform 0.15s;
  }
  .arrow.up {
    transform: rotate(180deg);
  }
  .grid {
    position: relative;
    isolation: isolate;
    display: grid;
    grid-template-columns: repeat(7, 1fr);
    gap: 2px;
    margin-top: 6px;
    min-height: 248px;
    align-content: start;
  }
  .wd {
    text-align: center;
    font-size: 12px;
    color: var(--sx-ink-3);
    padding: 2px 0 4px;
  }
  .day {
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 5px 0 6px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .wd.weekend {
    color: var(--sx-accent-ink);
  }
  /* Saturday and Sunday as one quiet band down the month, behind the days */
  .grid::before {
    content: "";
    position: absolute;
    z-index: -1;
    top: 0;
    bottom: 0;
    right: 0;
    width: calc(2 * (100% - 12px) / 7 + 2px);
    border-radius: var(--sx-radius-m);
    background: color-mix(in srgb, var(--sx-accent-soft) 45%, transparent);
    pointer-events: none;
  }
  .day:hover {
    background: var(--sx-hover);
  }
  .day.selected {
    background: var(--sx-accent-soft);
  }
  .num {
    font-size: 14px;
    font-weight: 500;
  }
  .selected .num {
    font-weight: 700;
  }
  .today .num {
    color: var(--sx-accent-ink);
  }
  .past:not(.selected) {
    opacity: 0.5;
  }
  .line {
    width: 60%;
    height: 3px;
    margin-top: 4px;
    display: flex;
    justify-content: center;
  }
  .sun {
    height: 3px;
    border-radius: 999px;
    background: linear-gradient(90deg, var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
  }
  .months {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
    margin-top: 10px;
    min-height: 248px;
    align-content: start;
  }
  .months button {
    height: 52px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-l);
    font-size: 14px;
    cursor: pointer;
  }
  .months button:hover {
    background: var(--sx-hover);
  }
  .months button.on {
    background: var(--sx-accent-soft);
    font-weight: 700;
  }
  .months button.now {
    color: var(--sx-accent-ink);
  }
  .foot {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 6px;
    padding-top: 6px;
    border-top: 1px solid var(--sx-line);
  }
  .hint {
    font-size: 11.5px;
    color: var(--sx-ink-3);
  }
  .quiet {
    border: 0;
    background: none;
    padding: 4px 8px;
    border-radius: var(--sx-radius-m);
    color: var(--sx-accent-ink);
    font-weight: 600;
    cursor: pointer;
  }
  .quiet:hover {
    background: var(--sx-accent-soft);
  }
</style>
