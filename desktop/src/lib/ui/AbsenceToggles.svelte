<script lang="ts">
  // The two questions about an entry (app-beschreibung.md §2, *Frei und weg*): independent of each
  // other, none chosen beforehand.
  import TrainIcon from "./TrainIcon.svelte";

  let {
    free,
    away,
    disabled = false,
    onchange,
  }: { free: boolean; away: boolean; disabled?: boolean; onchange: (free: boolean, away: boolean) => void } = $props();
</script>

<div class="toggles">
  <button type="button" class:on={free} aria-pressed={free} {disabled} onclick={() => onchange(!free, away)}>
    <span aria-hidden="true">☀</span>Ich habe frei
  </button>
  <button type="button" class:on={away} aria-pressed={away} {disabled} onclick={() => onchange(free, !away)}>
    <TrainIcon />Ich bin weg
  </button>
</div>

<style>
  .toggles {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 12px;
    border: 1px solid var(--sx-line-strong);
    border-radius: 999px;
    background: var(--sx-bg);
    color: var(--sx-ink);
    cursor: pointer;
  }
  button:hover {
    border-color: var(--dl-free);
  }
  .on {
    border-color: var(--dl-free);
    background: color-mix(in srgb, var(--dl-free) 16%, var(--sx-bg));
    font-weight: 600;
  }
</style>
