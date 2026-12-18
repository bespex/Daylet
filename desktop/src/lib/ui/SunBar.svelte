<script lang="ts">
  // One daylight bar: the frame in the accent, appointments as darker blocks, a line at `now` (minutes
  // since midnight, or null), a grey veil while shadow is open, grey for a day that is over.
  import type { Sun } from "../types";

  let {
    sun,
    shadow = false,
    past = false,
    now = null,
    height = 12,
    label,
  }: { sun: Sun; shadow?: boolean; past?: boolean; now?: number | null; height?: number; label: string } = $props();

  const span = $derived(Math.max(1, sun.frameEnd - sun.frameStart));
  const pos = (m: number) => (Math.min(Math.max(m - sun.frameStart, 0), span) / span) * 100;
</script>

<div class="bar" class:shadow class:past style:height={`${height}px`} role="img" aria-label={label}>
  {#each sun.busy as [start, end] (start)}
    <span class="busy" style:left={`${pos(start)}%`} style:width={`${pos(end) - pos(start)}%`}></span>
  {/each}
  {#if now !== null && now > sun.frameStart && now < sun.frameEnd}
    <span class="now" style:left={`${pos(now)}%`}></span>
  {/if}
  <span class="veil"></span>
</div>

<style>
  .bar {
    position: relative;
    border-radius: 999px;
    overflow: hidden;
    background: linear-gradient(90deg, var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
    box-shadow: 0 0 10px -1px var(--dl-glow);
  }
  .past {
    background: var(--sx-line-strong);
    box-shadow: none;
  }
  .busy {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--dl-busy);
  }
  .past .busy {
    background: var(--sx-ink-3);
  }
  .now {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--sx-ink);
  }
  .veil {
    position: absolute;
    inset: 0;
    background: var(--dl-shadow);
    opacity: 0;
    transition: opacity 0.3s;
  }
  .shadow .veil {
    opacity: var(--dl-veil);
  }
</style>
