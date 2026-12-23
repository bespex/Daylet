<script lang="ts">
  // The sun band (app-beschreibung.md §2), as on the phone: the week on top, then the daylight bar of
  // the day with a line at the current time today and a grey veil while shadow is open, below it one
  // line: the sentence on the left, the open shadow short on the right. The date stands in the head.
  // In the week view only the week stays. The mouse wheel anywhere on the band turns the week.
  import type { AbsenceSpan, Day } from "../types";
  import { dayAndMonth, phrase, shadowCount, shadowShort } from "../words";
  import AbsenceCard from "./AbsenceCard.svelte";
  import SpexButton from "./SpexButton.svelte";
  import TrainIcon from "./TrainIcon.svelte";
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
    onanswer,
  }: {
    day: Day;
    nowMinutes: number;
    week?: boolean;
    /** The events are not read yet: no sentence about free time. */
    unread?: boolean;
    onselect: (date: string) => void;
    onstep: (days: number) => void;
    onweek: () => void;
    /** Free, away? The answer about an entry of this day. */
    onanswer?: (span: AbsenceSpan, free: boolean, away: boolean) => void;
  } = $props();

  // The mark of the day: what was said about its entries, or that nothing was said yet (unless the
  // card below asks just that). A click opens the card to change it.
  const spans = $derived(unread || !onanswer ? [] : (day.spans ?? []));
  const away = $derived(spans.some((s) => s.away));
  const free = $derived(spans.some((s) => s.free));
  const open = $derived(
    spans.some((s) => !s.answered && !(s.uid === day.question?.uid && s.date === day.question.date)),
  );
  /** The day whose entries are being placed. */
  let placing = $state<string | null>(null);

  /** Esc closes the cards first, wherever the focus is; only the next one closes Daylet. */
  function onkeydowncapture(e: KeyboardEvent): void {
    if (e.key !== "Escape" || placing !== day.date) return;
    e.stopPropagation();
    placing = null;
  }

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

<svelte:window {onkeydowncapture} />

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
        {#if away || free || open}
          <button
            class="mark"
            class:said={away || free}
            aria-expanded={placing === day.date}
            title="Frei? Weg? Ändern"
            onclick={() => (placing = placing === day.date ? null : day.date)}
          >
            {#if away}<TrainIcon />Verreist{/if}
            {#if away && free}<span aria-hidden="true">·</span>{/if}
            {#if free}<span aria-hidden="true">☀</span>Frei{/if}
            {#if !away && !free}Einordnen{/if}
          </button>
        {/if}
        {#if day.open > 0}
          <span class="open" title={shadowCount(day.open)}><i class="dot"></i>{shadowShort(day.open)}</span>
        {/if}
        {#if !unread}
          <span class="glasses"><SpexButton kind="day" id={day.date} title={dayAndMonth(day.date, day.today)} /></span>
        {/if}
      </div>
      {#if placing === day.date}
        <div class="cards">
          {#each spans as s (s.uid + s.date)}
            <AbsenceCard
              span={s}
              today={day.today}
              onanswer={(f, a) => {
                placing = null;
                onanswer?.(s, f, a);
              }}
            />
          {/each}
        </div>
      {/if}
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
  .mark {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 10px;
    border: 1px solid var(--sx-line-strong);
    border-radius: 999px;
    background: var(--sx-bg);
    color: var(--sx-ink-2);
    font-size: 12.5px;
    white-space: nowrap;
    cursor: pointer;
  }
  .mark.said {
    border-color: var(--dl-free);
    color: var(--sx-ink);
  }
  /* As high as the line without it. */
  .glasses {
    margin: -8px -8px -8px 0;
  }
  .cards {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 8px;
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
