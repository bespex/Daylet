<script lang="ts">
  // The four leads of a preparation (app-beschreibung.md §4). A press leaves the focus where it is, so
  // that a name being typed beside them stays open.
  import { LEADS, leadLabel } from "../words";
  import type { Lead } from "../types";

  let { lead, onpick }: { lead: Lead; onpick: (lead: Lead) => void } = $props();
</script>

<div class="chips" role="radiogroup" aria-label="Vorlauf">
  {#each LEADS as l (l)}
    <button
      type="button"
      class="chip"
      class:on={l === lead}
      role="radio"
      aria-checked={l === lead}
      onpointerdown={(e) => e.preventDefault()}
      onclick={() => onpick(l)}
    >
      {leadLabel(l)}
    </button>
  {/each}
</div>

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    min-height: 30px;
    padding: 0 10px;
    border: 1px solid var(--sx-line);
    border-radius: 10px;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .chip:hover {
    background: var(--sx-hover);
  }
  .chip.on {
    border-color: var(--sx-ink);
    box-shadow: inset 0 0 0 0.5px var(--sx-ink);
    color: var(--sx-ink);
  }
</style>
