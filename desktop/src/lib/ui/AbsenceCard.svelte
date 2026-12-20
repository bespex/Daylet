<script lang="ts">
  // Asks about one entry whether the user is free and whether they are away; also to change the
  // answer later. Nothing is chosen beforehand, and choosing nothing is an answer as well.
  import { untrack } from "svelte";
  import type { AbsenceSpan } from "../types";
  import { spanDays } from "../words";
  import AbsenceToggles from "./AbsenceToggles.svelte";

  let {
    span,
    today,
    onanswer,
  }: { span: AbsenceSpan; today: string; onanswer: (free: boolean, away: boolean) => void } = $props();

  // Taken once: the day is read anew now and then, and what is chosen so far has to stay. Another
  // entry gets a card of its own (keyed where the card is used).
  let free = $state(untrack(() => span.free));
  let away = $state(untrack(() => span.away));
</script>

<article class="card">
  {#if !span.answered}<div class="kicker">Kurz gefragt</div>{/if}
  <div class="title">{span.title} <span class="when">{spanDays(span, today)}</span></div>
  <div class="row">
    <AbsenceToggles {free} {away} onchange={(f, a) => ([free, away] = [f, a])} />
    <button class="done" onclick={() => onanswer(free, away)}>{free || away ? "Fertig" : "Nichts davon"}</button>
  </div>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid color-mix(in srgb, var(--dl-free) 40%, var(--sx-line));
    border-radius: var(--sx-radius-l);
    background: color-mix(in srgb, var(--dl-free) 7%, var(--sx-bg));
  }
  .kicker {
    font-size: 11px;
    font-weight: 700;
    color: var(--dl-free);
  }
  .title {
    font-weight: 600;
  }
  .when {
    font-weight: 400;
    color: var(--sx-ink-2);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-top: 4px;
  }
  .done {
    margin-left: auto;
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-accent-ink);
    font-weight: 600;
    cursor: pointer;
  }
  .done:hover {
    background: var(--sx-hover);
  }
</style>
