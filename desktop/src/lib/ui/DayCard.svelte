<script lang="ts">
  // The look at a day under the mouse, as the sheet of the phone's planner (Outlook.kt, OutlookDayPeek):
  // what stands in it, *Tag öffnen* and *Termin hier*.
  import { onMount } from "svelte";
  import type { WeekDay } from "../types";
  import { dayAndMonth, phrase } from "../words";

  let {
    day,
    today,
    at,
    suggest,
    onopenday,
    onnew,
    onhold,
  }: {
    day: WeekDay;
    today: string;
    /** The day the card belongs to. */
    at: DOMRect;
    /** Where the new appointment is laid, if a window is looked for (HH:MM). */
    suggest: string | null;
    onopenday: () => void;
    onnew: () => void;
    /** The mouse is on the card: it stays. */
    onhold: (held: boolean) => void;
  } = $props();

  const MOST = 6;
  let card: HTMLElement;
  let left = $state(0);
  let top = $state(0);

  onMount(() => {
    // beside the day, inside the window
    const r = card.getBoundingClientRect();
    left = at.right + r.width + 6 <= window.innerWidth ? at.right + 2 : Math.max(4, at.left - r.width - 2);
    top = Math.max(4, Math.min(at.top, window.innerHeight - r.height - 6));
  });

  const line = $derived(day.date < today ? "" : phrase(day.sun.phrase, day.date === today));
</script>

<div
  class="card"
  role="group"
  aria-label={dayAndMonth(day.date, today)}
  bind:this={card}
  style:left={`${left}px`}
  style:top={`${top}px`}
  onpointerenter={() => onhold(true)}
  onpointerleave={() => onhold(false)}
>
  <strong>
    {dayAndMonth(day.date, today)}
    {#if day.free}<span class="free">frei</span>{/if}
  </strong>
  {#if line}<p class="line">{line}</p>{/if}
  {#each day.agenda.slice(0, MOST) as a, i (i)}<p class="what">{a}</p>{/each}
  {#if day.agenda.length > MOST}<p class="line">und {day.agenda.length - MOST} weitere</p>{/if}
  <div class="do">
    <button onclick={onopenday}>Tag öffnen</button>
    <button class="fill" onclick={onnew}>{suggest ? `Termin (${suggest})` : "Termin hier"}</button>
  </div>
</div>

<style>
  .card {
    position: fixed;
    z-index: 15;
    width: 236px;
    box-sizing: border-box;
    padding: 10px 12px 12px;
    border: 1px solid var(--sx-overlay-line, var(--sx-line));
    border-radius: var(--sx-radius-l);
    background: var(--sx-overlay, var(--sx-raised));
    box-shadow: var(--sx-shadow-2);
  }
  strong {
    display: flex;
    justify-content: space-between;
    font-size: 14px;
  }
  .free {
    font-size: 12px;
    color: var(--dl-free);
  }
  p {
    margin: 3px 0 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .line {
    color: var(--sx-ink-2);
    font-size: 12px;
  }
  .do {
    display: flex;
    gap: 6px;
    margin-top: 10px;
  }
  .do button {
    flex: 1;
    padding: 6px 4px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: none;
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }
  .do button:hover {
    background: var(--sx-hover);
  }
  .do .fill {
    border-color: transparent;
    background: var(--sx-accent);
    color: var(--sx-on-accent, var(--sx-ink));
  }
</style>
