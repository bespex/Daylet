<script lang="ts">
  // The sun band (app-beschreibung.md §2): the daylight bar of the day, a line at the current time
  // today, a grey veil while shadow is open; below it a sentence instead of a number.
  import type { Day } from "../types";
  import { longDate, phrase, shadowCount } from "../words";
  import SunBar from "./SunBar.svelte";

  let { day, nowMinutes }: { day: Day; nowMinutes: number } = $props();

  const isToday = $derived(day.date === day.today);
  const sentence = $derived(phrase(day.sun.phrase, isToday));
</script>

<section class="band">
  <div class="title">{longDate(day.date)}{isToday ? " · Heute" : ""}</div>
  <SunBar
    sun={day.sun}
    shadow={day.open > 0}
    now={isToday ? nowMinutes : null}
    label={`${sentence}, ${day.sun.freePercent} % frei`}
  />
  <div class="sentence">
    {#if sentence}<strong>{sentence}</strong> ·{/if}
    {shadowCount(day.open)}
  </div>
</section>

<style>
  .band {
    padding: 12px 16px;
    background: linear-gradient(180deg, var(--dl-band), color-mix(in srgb, var(--dl-band) 45%, var(--sx-bg)));
    border-bottom: 1px solid var(--sx-line);
  }
  .title {
    font-weight: 600;
    margin-bottom: 8px;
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
