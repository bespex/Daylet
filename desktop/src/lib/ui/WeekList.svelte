<script lang="ts">
  // The week as a list in the style of a calendar sheet (app-beschreibung.md §7): per day the
  // weekday and date on the left, on the right the appointments with the colour of their calendar,
  // the free stretches between them and, today, the line for now with the time. No grid, no month.
  // A click on a day opens it, a click on an appointment its sheet.
  import type { Day } from "../types";
  import { dayOfMonth, free, longDay, weekday, weekend } from "../words";
  import type { EventRef } from "./DayList.svelte";

  let { day, onselect, onopen }: { day: Day; onselect: (date: string) => void; onopen?: (e: EventRef) => void } =
    $props();
</script>

<div class="week">
  {#each day.week as d (d.date)}
    {@const past = d.date < day.today}
    {@const today = d.date === day.today}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="day" class:past class:today class:weekend={weekend(d.date)} onclick={() => onselect(d.date)}>
      <button class="date" title={longDay(d.date, day.today)} onclick={(e) => (e.stopPropagation(), onselect(d.date))}>
        <span class="wd">{weekday(d.date)}</span>
        <span class="num">{dayOfMonth(d.date)}</span>
        <i class="dot" class:on={d.open > 0 && !past} aria-label={d.open > 0 && !past ? "Schatten" : undefined}></i>
      </button>
      <span class="items">
        {#if d.entries.length === 0}<span class="none">nichts</span>{/if}
        {#each d.entries as e, i (i)}
          {#if e.kind === "event"}
            <button
              class="event"
              class:gone={e.past || e.paused}
              class:paused={e.paused}
              style:--stroke={e.birthday ? "var(--sx-accent)" : (e.color ?? "var(--sx-line-strong)")}
              title="Termin ansehen"
              onclick={(ev) => {
                if (!onopen) return;
                ev.stopPropagation();
                onopen({
                  uid: e.uid,
                  date: e.date ?? d.date,
                  title: e.title,
                  calendar: e.calendar ?? null,
                  slot: e.own === undefined ? e.slot : e.own,
                });
              }}
            >
              <span class="tm">{e.slot ? `${e.slot.start}–${e.slot.end}` : "ganztägig"}</span>
              <span class="title">{e.title}</span>
              {#if e.open > 0}<span class="open">{e.open} offen</span>{/if}
            </button>
          {:else if e.kind === "free"}
            <span class="free">☀ {free(e.from, e.until, d.sun.frameStart, d.sun.frameEnd)}</span>
          {:else}
            <span class="now"><span class="line"></span><b>{e.time}</b></span>
          {/if}
        {/each}
      </span>
    </div>
  {/each}
</div>

<style>
  .week {
    display: flex;
    flex-direction: column;
    padding: 6px 16px 24px 10px;
  }
  .day {
    display: flex;
    gap: 14px;
    padding: 10px 6px;
    border: 0;
    border-bottom: 1px solid var(--sx-line);
    background: none;
    text-align: left;
    cursor: pointer;
    color: inherit;
    font: inherit;
  }
  /* the weekend: Saturday and Sunday in the accent and in capitals, no tint */
  .weekend .wd {
    color: var(--sx-accent-ink);
    text-transform: uppercase;
  }
  .day:hover {
    background: var(--sx-hover);
  }
  .past {
    opacity: 0.5;
  }
  .date {
    width: 40px;
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .wd {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .num {
    font-size: 21px;
    font-weight: 500;
    line-height: 25px;
  }
  .today .wd,
  .today .num {
    color: var(--sx-accent-ink);
  }
  .dot {
    width: 5px;
    height: 5px;
    margin-top: 3px;
    border-radius: 50%;
  }
  .dot.on {
    background: var(--sx-ink-3);
  }
  .items {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .event {
    display: flex;
    align-items: baseline;
    gap: 10px;
    padding: 3px 6px 3px 9px;
    border: 0;
    border-left: 3px solid var(--stroke);
    border-radius: 0 var(--sx-radius-m) var(--sx-radius-m) 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .event:hover {
    background: var(--sx-hover);
  }
  .gone {
    opacity: 0.5;
  }
  .paused .title {
    text-decoration: line-through;
  }
  .tm {
    width: 86px;
    flex: none;
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .title {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .open {
    flex: none;
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .open::before {
    content: "";
    display: inline-block;
    width: 6px;
    height: 6px;
    margin-right: 4px;
    border-radius: 50%;
    background: var(--sx-ink-3);
    vertical-align: 1px;
  }
  .free {
    padding: 1px 0 1px 12px;
    font-size: 12px;
    color: var(--sx-accent-ink);
  }
  .none {
    padding-top: 4px;
    font-size: 13px;
    color: var(--sx-ink-3);
  }
  .now {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 5px 0;
    font-size: 12px;
  }
  .now .line {
    position: relative;
    flex: 1;
    height: 2px;
    background: var(--sx-ink);
  }
  .now .line::before {
    content: "";
    position: absolute;
    left: -4px;
    top: -3px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--sx-ink);
  }
</style>
