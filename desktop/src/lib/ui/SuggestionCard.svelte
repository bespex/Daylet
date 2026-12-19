<script lang="ts">
  // The one suggestion card (app-beschreibung.md §3): what and when, why Daylet suggests it, the
  // type's preparations to tick on and off, Übernehmen or Ignorieren. Nothing comes into being
  // without consent.
  import type { Suggestion } from "../types";
  import { leadLabel, reason, shortDate } from "../words";

  let {
    suggestion,
    onaccept,
    ondismiss,
  }: { suggestion: Suggestion; onaccept: (chosen: number[]) => void; ondismiss: () => void } = $props();

  // All chosen at first; a new suggestion starts afresh.
  let chosen = $state<boolean[]>([]);
  $effect(() => {
    chosen = suggestion.preparations.map(() => true);
  });
  const any = $derived(chosen.some(Boolean));
</script>

<article class="card">
  <div class="kicker">Vorschlag · {suggestion.typeName}</div>
  <div class="title">{suggestion.title} <span class="when">({shortDate(suggestion.date)})</span></div>
  <div class="why">{reason(suggestion.reason)}</div>
  <div class="items">
    {#each suggestion.preparations as p, i (i)}
      <button class="item" class:on={chosen[i]} aria-pressed={chosen[i]} onclick={() => (chosen[i] = !chosen[i])}>
        <span class="box">
          {#if chosen[i]}✓{/if}
        </span>
        <span>{p.title}</span>
        {#if p.lead !== "sameDay"}<span class="lead">{leadLabel(p.lead)}</span>{/if}
      </button>
    {/each}
  </div>
  <div class="actions">
    <button class="ghost" onclick={ondismiss}>Ignorieren</button>
    <button class="fill" disabled={!any} onclick={() => onaccept(chosen.flatMap((on, i) => (on ? [i] : [])))}>
      Übernehmen
    </button>
  </div>
</article>

<style>
  .card {
    border: 1px solid color-mix(in srgb, var(--sx-accent) 35%, var(--sx-line));
    background: color-mix(in srgb, var(--sx-accent) 9%, var(--sx-bg));
    border-radius: var(--sx-radius-l);
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .kicker {
    font-size: 11px;
    font-weight: 700;
    color: var(--sx-accent-ink);
  }
  .title {
    font-weight: 600;
  }
  .when {
    white-space: nowrap;
    font-weight: 400;
    color: var(--sx-ink-2);
  }
  .why {
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .items {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 14px;
    margin: 6px 0 2px;
  }
  .item {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: 0;
    background: none;
    padding: 2px 0;
    cursor: pointer;
    color: var(--sx-ink-2);
  }
  .item.on {
    color: var(--sx-ink);
  }
  .box {
    width: 14px;
    height: 14px;
    display: grid;
    place-items: center;
    font-size: 10px;
    border-radius: 3px;
    border: 1.5px solid var(--sx-line-strong);
    color: var(--sx-on-accent);
  }
  .on .box {
    background: var(--sx-accent);
    border-color: var(--sx-accent);
  }
  .lead {
    font-size: 11px;
    color: var(--sx-ink-3);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
  .ghost,
  .fill {
    border: 0;
    padding: 5px 12px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font-weight: 600;
  }
  .ghost {
    background: none;
    color: var(--sx-ink-2);
  }
  .ghost:hover {
    background: var(--sx-hover);
  }
  .fill {
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .fill:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
