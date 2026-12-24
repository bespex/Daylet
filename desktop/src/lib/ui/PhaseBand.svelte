<script lang="ts">
  // The top of zoom level T, as on the phone (ZoomViews.kt, DayTopBand): morning, afternoon and
  // evening as three cards under their own light, with a line on the chosen one below them.
  import type { Day, PartOfDay } from "../types";
  import { PHASES, phaseMood } from "../words";

  let {
    day,
    phase,
    onphase,
    onstep,
  }: {
    day: Day;
    phase: PartOfDay;
    onphase: (p: PartOfDay) => void;
    /** The part before (-1) or after (1), on into the next day. */
    onstep: (by: number) => void;
  } = $props();

  const inPhase = (p: PartOfDay) => day.agenda.filter((a) => (a.phase ?? "morning") === p);
  const count = $derived(inPhase(phase).length);

  /** Where an appointment lies in the small bar of its part, in percent; null: in the night before. */
  function bar(p: PartOfDay, slot: { start: string; end: string }): { left: number; width: number } | null {
    const { from, to } = PHASES[p];
    const minute = (t: string) => Number(t.slice(0, 2)) * 60 + Number(t.slice(3));
    const begins = minute(slot.start);
    const ends = minute(slot.end);
    const end = ends > begins ? ends : ends < begins ? ends + 1440 : begins + 45;
    if (end <= from) return null;
    const start = Math.max(begins, from);
    const left = Math.min(100, ((start - from) / (to - from)) * 100);
    return { left, width: Math.min(100 - left, Math.max(12, ((end - start) / (to - from)) * 100)) };
  }

  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    if (e.ctrlKey) return;
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 4) return;
    e.preventDefault();
    const now = performance.now();
    if (now < wheelUntil) return;
    wheelUntil = now + 350;
    onstep(delta > 0 ? 1 : -1);
  }
</script>

<section class="band" {onwheel}>
  <div class="sky {phase}" aria-hidden="true"></div>
  <div class="cards">
    <button class="turn" aria-label="Früher" title="Früher (←)" onclick={() => onstep(-1)}>‹</button>
    {#each Object.entries(PHASES) as [id, p] (id)}
      {@const part = id as PartOfDay}
      {@const events = inPhase(part)}
      <button class="card" class:on={part === phase} aria-pressed={part === phase} onclick={() => onphase(part)}>
        <span class="head">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            {#if part === "morning"}
              <path d="M3 18h18M7 18a5 5 0 0 1 10 0M12 5v3M6 9l2 2M18 9l-2 2" />
            {:else if part === "afternoon"}
              <circle cx="12" cy="12" r="4.5" />
              <path d="M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2" />
            {:else}
              <path d="M17 15a7 7 0 0 1-8-9 7.5 7.5 0 1 0 8 9z" />
            {/if}
          </svg>
          <span class="count">{events.length || "frei"}</span>
        </span>
        <strong>{p.label}</strong>
        <span class="range">{p.range} Uhr</span>
        <span class="mini">
          {#each events as a, i (i)}
            {#if a.slot}
              {@const b = bar(part, a.slot)}
              {#if b}<i style:left={`${b.left}%`} style:width={`${b.width}%`}></i>{/if}
            {/if}
          {/each}
        </span>
      </button>
    {/each}
    <button class="turn" aria-label="Später" title="Später (→)" onclick={() => onstep(1)}>›</button>
  </div>
  <p class="mood">{phaseMood(phase, count)}</p>
</section>

<style>
  .band {
    position: relative;
    overflow: hidden;
    padding: 12px 4px 9px;
    background: linear-gradient(var(--dl-ph-band-top), var(--dl-ph-band-mid), var(--dl-ph-band-bottom));
    border-bottom: 1px solid var(--dl-ph-card-border);
    color: var(--dl-ph-ink);
  }
  .sky {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .sky.morning {
    background: radial-gradient(circle at 22% 95%, var(--dl-ph-glow), transparent 55%);
  }
  .sky.afternoon {
    background: radial-gradient(circle at 55% 90%, var(--dl-ph-glow), transparent 60%);
  }
  /* the moon's glow and a few stars */
  .sky.evening {
    background:
      radial-gradient(1.3px 1.3px at 12% 14%, #f7e7bd, transparent 100%),
      radial-gradient(1px 1px at 26% 9%, #f7e7bd, transparent 100%),
      radial-gradient(1.4px 1.4px at 41% 7%, #f7e7bd, transparent 100%),
      radial-gradient(1.1px 1.1px at 57% 9%, #f7e7bd, transparent 100%),
      radial-gradient(1px 1px at 93% 11%, #f7e7bd, transparent 100%),
      radial-gradient(1.2px 1.2px at 3% 40%, #f7e7bd, transparent 100%),
      radial-gradient(circle at 74% 18%, var(--dl-ph-glow), transparent 45%);
  }
  .cards {
    position: relative;
    display: flex;
    align-items: stretch;
    gap: 8px;
  }
  .turn {
    flex: none;
    width: 26px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    color: var(--dl-ph-ink-2);
    font-size: 20px;
    cursor: pointer;
  }
  .turn:hover {
    background: var(--dl-ph-accent-soft);
  }
  .card {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 9px 11px 11px;
    border: 1.5px solid transparent;
    border-radius: 16px;
    background: color-mix(in srgb, var(--dl-ph-card) 58%, transparent);
    color: var(--dl-ph-ink);
    text-align: left;
    cursor: pointer;
  }
  .card:hover {
    background: color-mix(in srgb, var(--dl-ph-card) 80%, transparent);
  }
  .card.on {
    background: var(--dl-ph-card);
    border-color: color-mix(in srgb, var(--dl-ph-accent) 72%, transparent);
  }
  .head {
    align-self: stretch;
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  svg {
    width: 21px;
    height: 21px;
    fill: none;
    stroke: var(--dl-ph-ink-2);
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .on svg {
    stroke: var(--dl-ph-accent);
  }
  .count {
    padding: 1px 7px;
    border-radius: 999px;
    background: color-mix(in srgb, var(--dl-ph-ink) 8%, transparent);
    color: var(--dl-ph-ink-3);
    font-size: 10.5px;
    font-weight: 700;
  }
  .on .count {
    background: var(--dl-ph-accent-soft);
    color: var(--dl-ph-accent);
  }
  .range {
    font-size: 10.5px;
    color: var(--dl-ph-ink-3);
  }
  .mini {
    position: relative;
    align-self: stretch;
    height: 4px;
    margin-top: 3px;
    border-radius: 2px;
    background: color-mix(in srgb, var(--dl-ph-accent) 28%, transparent);
  }
  .mini i {
    position: absolute;
    top: 0;
    height: 4px;
    border-radius: 2px;
    background: var(--dl-ph-ink-2);
  }
  .on .mini i {
    background: var(--dl-ph-accent);
  }
  .mood {
    position: relative;
    margin: 9px 12px 0;
    font-weight: 600;
  }
</style>
