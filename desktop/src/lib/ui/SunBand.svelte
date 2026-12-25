<script lang="ts">
  // The sun band (app-beschreibung.md §2), as on the phone: the week on top, then the daylight bar of
  // the day with a line at the current time today and a grey veil while shadow is open, below it one
  // line: the sentence on the left, the open shadow short on the right. The date stands in the head.
  // In the week view only the week stays. The mouse wheel anywhere on the band turns the week.
  import type { Day } from "../types";
  import { dayAndMonth, phrase, shadowCount, shadowShort } from "../words";
  import SpexButton from "./SpexButton.svelte";
  import SunBar from "./SunBar.svelte";
  import WeekStrip from "./WeekStrip.svelte";

  let {
    day,
    nowMinutes,
    week = false,
    unread = false,
    onselect,
    onstep,
    onweek,
  }: {
    day: Day;
    nowMinutes: number;
    week?: boolean;
    /** The events are not read yet: no sentence about free time. */
    unread?: boolean;
    onselect: (date: string) => void;
    onstep: (days: number) => void;
    onweek: () => void;
  } = $props();

  const isToday = $derived(day.date === day.today);
  const sentence = $derived(unread ? "" : phrase(day.sun.phrase, isToday));

  // One step per turn of the wheel, however many events a touchpad sends for it.
  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    if (e.ctrlKey) return; // zooms
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 4) return;
    e.preventDefault();
    const now = performance.now();
    if (now < wheelUntil) return;
    wheelUntil = now + 350;
    onstep(delta > 0 ? 7 : -7);
  }
</script>

<section class="band" {onwheel}>
  <WeekStrip {day} {week} {onselect} {onstep} {onweek} />
  {#if !week}
    <div class="sunline">
      <SunBar
        sun={day.sun}
        shadow={day.open > 0}
        now={isToday ? nowMinutes : null}
        height={14}
        label={`${sentence}, ${day.sun.freePercent} % frei`}
      />
      <div class="sentence">
        <strong>{sentence}</strong>
        {#if day.open > 0}
          <span class="open" title={shadowCount(day.open)}><i class="dot"></i>{shadowShort(day.open)}</span>
        {/if}
        {#if !unread}
          <span class="glasses"><SpexButton kind="day" id={day.date} title={dayAndMonth(day.date, day.today)} /></span>
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .band {
    padding: 8px 10px 10px;
    background: linear-gradient(180deg, var(--dl-band), color-mix(in srgb, var(--dl-band) 45%, var(--sx-bg)));
    border-bottom: 1px solid var(--sx-line);
  }
  .sunline {
    padding: 10px 10px 0;
  }
  .sentence {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-top: 8px;
    min-height: 18px;
    font-size: 14px;
  }
  .sentence strong {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--sx-ink);
    font-weight: 600;
  }
  /* As high as the line without it. */
  .glasses {
    margin: -8px -8px -8px 0;
  }
  .open {
    display: flex;
    align-items: center;
    gap: 5px;
    color: var(--sx-ink-2);
    white-space: nowrap;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--dl-shadow);
  }
</style>
