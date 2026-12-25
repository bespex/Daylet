<script lang="ts">
  // Preparations whose event left its day without saying where to: Daylet asks instead of dropping
  // them. The next day of the event is offered.
  import type { Lost } from "../types";
  import { dayAndMonth } from "../words";

  let { lost, today, onanswer }: { lost: Lost; today: string; onanswer: (to: string | null) => void } = $props();
</script>

<article class="card">
  <div class="kicker">Kurz gefragt</div>
  <div class="title">{lost.title} ist am {dayAndMonth(lost.date, today)} nicht mehr im Kalender.</div>
  <div class="what">Vorbereitet war: {lost.preparations.join(", ")}</div>
  <div class="row">
    <button onclick={() => onanswer(null)}>Entfernen</button>
    <button class="take" onclick={() => onanswer(lost.to)}>Mitnehmen zu {dayAndMonth(lost.to, today)}</button>
  </div>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    background: var(--sx-raised);
  }
  .kicker {
    font-size: 11px;
    font-weight: 700;
    color: var(--sx-ink-2);
  }
  .title {
    font-weight: 600;
  }
  .what {
    color: var(--sx-ink-2);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 4px;
  }
  button {
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    cursor: pointer;
  }
  .take {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  button:hover {
    background: var(--sx-hover);
  }
</style>
