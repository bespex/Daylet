<script lang="ts">
  // The week's sun picture (app-beschreibung.md §7): seven daylight bars, one per day, with the
  // appointments as darker blocks and a grey veil while shadow lies on the day; below each the
  // sentence and the shadow. Days that are over are grey. A click opens the day. No calendar grid.
  import type { Day } from "../types";
  import { dayOfMonth, phrase, weekday } from "../words";
  import SunBar from "./SunBar.svelte";

  let { day, nowMinutes, onselect }: { day: Day; nowMinutes: number; onselect: (date: string) => void } = $props();
</script>

<div class="week">
  {#each day.week as d (d.date)}
    {@const past = d.date < day.today}
    {@const today = d.date === day.today}
    {@const sentence = phrase(d.sun.phrase, today)}
    <button
      class="row"
      class:past
      class:today
      title={d.agenda.join(" · ") || "Keine Termine"}
      onclick={() => onselect(d.date)}
    >
      <span class="name"><b>{weekday(d.date)}</b> {dayOfMonth(d.date)}.</span>
      <span class="body">
        <SunBar
          sun={d.sun}
          shadow={d.open > 0 && !past}
          {past}
          now={today ? nowMinutes : null}
          height={10}
          label={sentence || "Tag vorbei"}
        />
        <span class="line">
          <span>{past ? (d.agenda.length ? `${d.agenda.length} Termine` : "") : sentence}</span>
          {#if d.open > 0 && !past}<span class="shadow">{d.open} Schatten</span>{/if}
        </span>
      </span>
    </button>
  {/each}
</div>

<style>
  .week {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 10px 12px;
  }
  .row {
    display: flex;
    align-items: flex-start;
    gap: 12px;
    padding: 8px 6px;
    border: 0;
    background: none;
    text-align: left;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .row:hover {
    background: var(--sx-hover);
  }
  .name {
    width: 48px;
    flex: none;
    color: var(--sx-ink-2);
    padding-top: 1px;
  }
  .today .name {
    color: var(--sx-accent-ink);
  }
  .past .name {
    color: var(--sx-ink-3);
  }
  .body {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .line {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .past .line {
    color: var(--sx-ink-3);
  }
  .shadow {
    color: var(--sx-ink-3);
  }
</style>
