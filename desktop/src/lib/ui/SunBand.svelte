<script lang="ts">
  // The sun band (app-beschreibung.md §2): the daylight bar from the frame's start to its end in the
  // accent, appointments as darker blocks, a line at the current time today, a grey veil while shadow
  // is open; below it a sentence instead of a number.
  import type { Day } from "../types";
  import { longDate, phrase, shadowCount } from "../words";

  let { day, nowMinutes }: { day: Day; nowMinutes: number } = $props();

  const isToday = $derived(day.date === day.today);
  const span = $derived(Math.max(1, day.sun.frameEnd - day.sun.frameStart));
  const pct = (m: number) => `${(Math.min(Math.max(m - day.sun.frameStart, 0), span) / span) * 100}%`;
  const sentence = $derived(phrase(day.sun.phrase, isToday));
  const showNow = $derived(isToday && nowMinutes > day.sun.frameStart && nowMinutes < day.sun.frameEnd);
</script>

<section class="band" class:shadow={day.open > 0}>
  <div class="title">{longDate(day.date)}{isToday ? " · Heute" : ""}</div>
  <div class="bar" role="img" aria-label={`${sentence}, ${day.sun.freePercent} % frei`}>
    {#each day.sun.busy as [start, end] (start)}
      <span class="busy" style:left={pct(start)} style:width={`calc(${pct(end)} - ${pct(start)})`}></span>
    {/each}
    {#if showNow}
      <span class="now" style:left={pct(nowMinutes)}></span>
    {/if}
    <span class="veil"></span>
  </div>
  <div class="sentence">
    {#if sentence}<strong>{sentence}</strong> ·{/if}
    {shadowCount(day.open)}
  </div>
</section>

<style>
  .band {
    padding: 12px 16px 12px;
    background: color-mix(in srgb, var(--sx-accent) 7%, var(--sx-bg));
    border-bottom: 1px solid var(--sx-line);
  }
  .title {
    font-weight: 600;
    margin-bottom: 8px;
  }
  .bar {
    position: relative;
    height: 12px;
    border-radius: 999px;
    overflow: hidden;
    background: var(--sx-accent);
  }
  .busy {
    position: absolute;
    top: 0;
    bottom: 0;
    background: color-mix(in srgb, var(--sx-accent) 55%, var(--sx-ink));
  }
  .now {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--sx-ink);
  }
  .veil {
    position: absolute;
    inset: 0;
    background: var(--dl-shadow);
    opacity: 0;
    transition: opacity 0.3s;
  }
  .shadow .veil {
    opacity: 0.22;
  }
  .sentence {
    margin-top: 8px;
    color: var(--sx-ink-2);
  }
  .sentence strong {
    color: var(--sx-ink);
    font-weight: 600;
  }
</style>
