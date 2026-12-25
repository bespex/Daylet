<script lang="ts">
  // The sheet of a preparation (app-beschreibung.md §4): its tick, its name, the event it is for, the
  // lead for this one event, resolving it for today, the event, removing it. What is changed here is
  // Daylet's own and counts at once. Esc closes it.
  import { onMount, tick } from "svelte";
  import type { Lead, Preparation } from "../types";
  import { dayAndMonth } from "../words";
  import LeadChips from "./LeadChips.svelte";
  import PrepRow from "./PrepRow.svelte";

  let {
    prep,
    today,
    ontoggle,
    onchange,
    onintend,
    onremove,
    onevent,
    onclose,
  }: {
    prep: Preparation;
    today: string;
    ontoggle: () => void;
    onchange: (change: { title?: string; lead?: Lead }) => void;
    onintend: (date: string | null) => void;
    onremove: () => void;
    /** Show its event; missing where that is open already. */
    onevent?: () => void;
    onclose: () => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  let title = $state(prep.title);
  let card = $state<HTMLElement>();

  let closed = false;

  function rename(): void {
    // the field loses the focus once more when the sheet goes
    if (closed || !prep) return;
    const t = title.trim();
    if (!t) title = prep.title;
    else if (t !== prep.title) onchange({ title: t });
  }

  function close(): void {
    rename();
    closed = true;
    onclose();
  }

  function onkeydown(e: KeyboardEvent): void {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopImmediatePropagation();
    close();
  }

  onMount(() => void tick().then(() => card?.focus()));
</script>

<!-- before the sheet of an event that may lie below -->
<svelte:window onkeydowncapture={onkeydown} />

<div
  class="backdrop"
  role="presentation"
  onpointerdown={(e) => {
    if (e.target === e.currentTarget) close();
  }}
>
  <div class="card" role="dialog" aria-modal="true" aria-label={prep.title} tabindex="-1" bind:this={card}>
    <button class="x" aria-label="Schließen" title="Schließen (Esc)" onclick={close}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
    </button>
    <input
      class="name"
      bind:value={title}
      aria-label="Vorbereitung"
      onblur={rename}
      onkeydown={(e) => e.key === "Enter" && (e.target as HTMLElement).blur()}
    />
    <p class="for">für {prep.event}, {dayAndMonth(prep.date, today)}</p>
    <PrepRow title={prep.done ? "Erledigt" : "Noch offen"} done={prep.done} plain {ontoggle} />
    <h3>Wann möchtest du daran denken?</h3>
    <LeadChips lead={prep.lead} onpick={(lead) => onchange({ lead })} />
    <div class="actions">
      {#if prep.mayLayBack}
        <button class="btn" onclick={() => onintend(null)}>Zurück nach Voraus legen</button>
      {:else if prep.mayIntend}
        <button class="btn" onclick={() => onintend(today)}>Für heute vornehmen</button>
      {/if}
      {#if onevent}<button class="btn" onclick={onevent}>Termin ansehen</button>{/if}
      <button class="btn remove" onclick={onremove}>Entfernen</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: absolute;
    inset: 0;
    z-index: 31;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
    background: color-mix(in srgb, var(--sx-ink) 28%, transparent);
  }
  .card {
    position: relative;
    box-sizing: border-box;
    width: min(460px, 100%);
    max-height: 100%;
    overflow-y: auto;
    padding: 20px 22px 18px;
    background: var(--sx-raised, var(--sx-bg));
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
    outline: none;
  }
  .x {
    position: absolute;
    top: 12px;
    right: 12px;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 50%;
    background: none;
    cursor: pointer;
  }
  .x:hover {
    background: var(--sx-hover);
  }
  .x svg {
    width: 16px;
    height: 16px;
    stroke: var(--sx-ink-2);
    stroke-width: 2;
    stroke-linecap: round;
  }
  .name {
    box-sizing: border-box;
    width: calc(100% - 36px);
    padding: 2px 0;
    border: 0;
    border-bottom: 1px solid transparent;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 20px;
    font-weight: 600;
  }
  .name:hover {
    border-bottom-color: var(--sx-line);
  }
  .name:focus {
    outline: none;
    border-bottom-color: var(--sx-accent);
  }
  .for {
    margin: 2px 0 10px;
    color: var(--sx-ink-2);
  }
  h3 {
    margin: 12px 0 8px;
    font-size: 13px;
    font-weight: 600;
    color: var(--sx-ink-2);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 18px;
  }
  .btn {
    min-height: 36px;
    padding: 6px 12px;
    border: 1px solid var(--sx-line-strong);
    border-radius: 12px;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .btn:hover {
    background: var(--sx-hover);
  }
  .remove {
    margin-left: auto;
    border-color: transparent;
    color: var(--sx-ink-2);
  }
</style>
