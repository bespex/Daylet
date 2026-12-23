<script lang="ts" module>
  /** The three zoom levels of the day view: the parts of the day, the day, the month. */
  export type Zoom = "t" | "w" | "m";
  export const ZOOMS: { id: Zoom; letter: string; name: string; key: string }[] = [
    { id: "t", letter: "T", name: "Tageszeiten", key: "1" },
    { id: "w", letter: "W", name: "Tag mit Woche", key: "2" },
    { id: "m", letter: "M", name: "Monat", key: "3" },
  ];
</script>

<script lang="ts">
  let { zoom, onzoom }: { zoom: Zoom; onzoom: (z: Zoom) => void } = $props();
</script>

<div class="pills" role="group" aria-label="Zoomstufe">
  {#each ZOOMS as z (z.id)}
    <button
      class:on={zoom === z.id}
      aria-pressed={zoom === z.id}
      aria-label={z.name}
      title={`${z.name} (${z.key}, Strg+Mausrad)`}
      onclick={() => onzoom(z.id)}
    >
      {z.letter}
    </button>
  {/each}
</div>

<style>
  .pills {
    display: flex;
    flex: none;
    gap: 2px;
    padding: 2px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--sx-ink) 8%, transparent);
  }
  button {
    width: 24px;
    height: 22px;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: none;
    color: var(--sx-ink-3);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }
  button.on {
    background: var(--sx-bg);
    color: var(--sx-accent-ink);
    font-weight: 700;
  }
</style>
