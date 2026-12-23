<script lang="ts">
  // The weeks in the middle of the planner instead of the time axis: a row for each, every day with
  // its lying sun bar and what is special about it. What repeats all the time is left out.
  import { eventsOf } from "../planner";
  import type { WeekDay } from "../types";
  import { dayOfMonth, headDate, longDay, weekend, weekNumber } from "../words";
  import SunBar from "./SunBar.svelte";

  let {
    weeks,
    routine,
    today,
    nowMinutes,
    selected,
    hit,
    dim,
    onselect,
    onopenday,
    onhover,
    onmenu,
  }: {
    weeks: WeekDay[][];
    /** Titles that are nothing special. */
    routine: string[];
    today: string;
    nowMinutes: number;
    selected: string;
    hit: (d: WeekDay) => boolean;
    dim: (d: WeekDay) => boolean;
    onselect: (date: string) => void;
    onopenday: (date: string) => void;
    onhover: (at: HTMLElement | null, date: string) => void;
    onmenu: (e: MouseEvent, date: string) => void;
  } = $props();

  let list: HTMLElement;
  // the chosen day stays in view, also when it is chosen elsewhere
  $effect(() => {
    void weeks;
    list.querySelector(`[data-date="${selected}"]`)?.scrollIntoView({ block: "nearest" });
  });

  const special = (d: WeekDay) => eventsOf(d).filter((e) => !routine.includes(e.title));
</script>

<div class="list" bind:this={list}>
  {#each weeks as week (week[0].date)}
    <div class="week">
      <span class="kw">KW<br /><b>{weekNumber(week[0].date)}</b></span>
      {#each week as d (d.date)}
        {@const own = special(d)}
        <button
          class="day"
          data-date={d.date}
          class:today={d.date === today}
          class:past={d.date < today}
          class:weekend={weekend(d.date)}
          class:selected={d.date === selected}
          class:free={d.free}
          class:hit={hit(d)}
          class:dim={dim(d)}
          onclick={() => onselect(d.date)}
          ondblclick={() => onopenday(d.date)}
          onpointerenter={(e) => onhover(e.currentTarget, d.date)}
          onpointerleave={() => onhover(null, d.date)}
          oncontextmenu={(e) => {
            e.preventDefault();
            onmenu(e, d.date);
          }}
        >
          <span class="num">
            {dayOfMonth(d.date) === "1" || d === weeks[0][0] ? headDate(d.date, today) : dayOfMonth(d.date)}
            {#if d.free}<i class="off">frei</i>{/if}
          </span>
          <SunBar
            sun={d.sun}
            past={d.date < today}
            now={d.date === today ? nowMinutes : null}
            height={8}
            label={longDay(d.date, today)}
          />
          {#each own.slice(0, 3) as e, i (i)}
            <span class="what" style:--c={e.color ?? "var(--sx-accent)"}>{e.title}</span>
          {/each}
          {#if own.length > 3}<span class="more">+ {own.length - 3} weitere</span>{/if}
        </button>
      {/each}
    </div>
  {/each}
</div>

<style>
  .list {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 8px 12px 0;
  }
  .week {
    display: flex;
    min-height: 86px;
    border-bottom: 1px solid var(--sx-line);
  }
  .kw {
    flex: none;
    width: 34px;
    padding-top: 8px;
    text-align: center;
    font-size: 10px;
    line-height: 1.35;
    color: var(--sx-ink-3);
  }
  .day {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 6px 6px 8px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    text-align: left;
    cursor: pointer;
  }
  .day:hover {
    background: var(--sx-hover);
  }
  .day.free {
    background: color-mix(in srgb, var(--dl-free) 12%, transparent);
  }
  .day.hit {
    background: color-mix(in srgb, var(--dl-noon) 26%, transparent);
  }
  .day.selected {
    box-shadow: inset 0 0 0 2px var(--sx-accent);
  }
  .past {
    opacity: 0.55;
  }
  .day.dim {
    opacity: 0.32;
  }
  .num {
    display: flex;
    justify-content: space-between;
    font-size: 13px;
    font-weight: 600;
  }
  .weekend .num,
  .today .num {
    color: var(--sx-accent-ink);
  }
  .today .num {
    font-weight: 800;
  }
  .off {
    font-style: normal;
    font-size: 11px;
    font-weight: 500;
    color: var(--dl-free);
  }
  .what {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    padding-left: 5px;
    border-left: 2px solid var(--c);
  }
  .more {
    font-size: 11px;
    color: var(--sx-ink-3);
  }
</style>
