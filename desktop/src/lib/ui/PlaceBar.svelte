<script lang="ts">
  // The day's sun with the event on it (benutzerfuehrung.md §4, Verschieben), as on the phone: the
  // mouse takes hold anywhere on the bar; on the event it pushes it along, elsewhere the event comes to
  // the pointer. Steps of 15 minutes. On the desktop also: the wheel and ←/→ (Shift: an hour) move it.
  import type { EventTime, Room } from "../types";
  import { clockOf, minuteOf } from "../words";

  const GRID = 15;

  let { room, time, onfrom }: { room: Room; time: EventTime; onfrom: (hhmm: string) => void } = $props();

  let bar: HTMLElement;
  /** While the mouse holds it, the stretch shown stays the same. */
  let held = $state<[number, number] | null>(null);
  /** Where the event is shown while it is pushed, before the core has answered. */
  let shownFrom = $state<number | null>(null);

  const from = $derived(shownFrom ?? minuteOf(time.from));
  const long = $derived(time.minutes);
  const frame = $derived<[number, number]>(held ?? [room.start, room.end]);
  const span = $derived(Math.max(1, frame[1] - frame[0]));
  const part = (m: number) => Math.min(1, Math.max(0, (m - frame[0]) / span)) * 100;

  const hours = $derived.by(() => {
    const first = Math.floor(frame[0] / 60);
    const last = Math.floor(frame[1] / 60);
    const all: number[] = [];
    for (let h = first; h <= last; h++) if ((h - first) % 3 === 0 && last - h >= 2) all.push(h);
    all.push(last);
    return all;
  });

  // a new answer from the core replaces what was shown on the way
  $effect(() => {
    void time.from;
    shownFrom = null;
  });

  function go(to: number): void {
    const latest = Math.max(frame[1] - long, minuteOf(time.from), frame[0]);
    const m = Math.min(Math.max(to, 0), Math.max(latest, 0), 24 * 60 - GRID);
    if (m === from) return;
    shownFrom = m;
    onfrom(clockOf(m));
  }

  function ondown(e: PointerEvent): void {
    if (e.button !== 0) return;
    e.preventDefault();
    bar.focus();
    bar.setPointerCapture(e.pointerId);
    const box = bar.getBoundingClientRect();
    const f: [number, number] = [room.start, room.end];
    const perPx = (f[1] - f[0]) / box.width;
    const at = (x: number) => f[0] + (x - box.left) * perPx;
    const near = 16 * perPx;
    const start = from;
    const p = at(e.clientX);
    const grip = p > start - near && p < start + long + near ? p - start : long / 2;
    held = f;
    const slide = (x: number) => {
      const raw = at(x) - grip;
      // held without moving it keeps its odd minute
      if (Math.abs(raw - start) < GRID / 2) return;
      go(Math.round(raw / GRID) * GRID);
    };
    slide(e.clientX);
    const move = (ev: PointerEvent) => slide(ev.clientX);
    const up = () => {
      held = null;
      bar.removeEventListener("pointermove", move);
      bar.removeEventListener("pointerup", up);
      bar.removeEventListener("pointercancel", up);
    };
    bar.addEventListener("pointermove", move);
    bar.addEventListener("pointerup", up);
    bar.addEventListener("pointercancel", up);
  }

  function by(minutes: number): void {
    const base = Math.round(from / GRID) * GRID;
    go(base === from ? from + minutes : minutes > 0 ? Math.ceil(from / GRID) * GRID : Math.floor(from / GRID) * GRID);
  }

  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    e.preventDefault();
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(d) < 2) return;
    const now = performance.now();
    if (now < wheelUntil) return;
    wheelUntil = now + 60;
    by(d > 0 ? GRID : -GRID);
  }

  function onkeydown(e: KeyboardEvent): void {
    const step = e.shiftKey ? 60 : GRID;
    if (e.key === "ArrowLeft" || e.key === "ArrowDown") by(-step);
    else if (e.key === "ArrowRight" || e.key === "ArrowUp") by(step);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  const left = $derived(part(from));
  const width = $derived(Math.max(part(from + long) - part(from), 2.5));
</script>

<div class="place">
  <div class="bubbles">
    <span class="bubble" style:left={`${Math.min(Math.max(left + width / 2, 6), 94)}%`}>{clockOf(from)}</span>
  </div>
  <div
    class="bar"
    class:held={!!held}
    bind:this={bar}
    role="slider"
    tabindex="0"
    aria-label="Beginn auf dem Tag verschieben"
    aria-valuemin={room.start}
    aria-valuemax={room.end}
    aria-valuenow={from}
    aria-valuetext={clockOf(from)}
    title="Ziehen, Mausrad oder ←/→ (Shift: Stunde)"
    onpointerdown={ondown}
    {onwheel}
    {onkeydown}
  >
    <div class="sun">
      {#each room.taken as [a, b] (a)}
        <span class="busy" style:left={`${part(a)}%`} style:width={`${part(b) - part(a)}%`}></span>
      {/each}
    </div>
    <span class="event" style:left={`min(${left}%, calc(100% - ${width}%))`} style:width={`${width}%`}></span>
  </div>
  <div class="hours">
    {#each hours as h (h)}
      <span style:left={`${part(h * 60)}%`}>{h}</span>
    {/each}
  </div>
</div>

<style>
  .place {
    user-select: none;
  }
  .bubbles {
    position: relative;
    height: 28px;
  }
  .bubble {
    position: absolute;
    bottom: 2px;
    transform: translateX(-50%);
    padding: 2px 10px;
    border-radius: 9px;
    background: var(--sx-ink);
    color: var(--sx-bg);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .bar {
    position: relative;
    height: 50px;
    cursor: grab;
    border-radius: 12px;
    outline: none;
    touch-action: none;
  }
  .bar.held {
    cursor: grabbing;
  }
  .bar:focus-visible {
    box-shadow: 0 0 0 2px var(--sx-focus, var(--sx-accent));
  }
  .sun {
    position: absolute;
    inset: 5px 0;
    border-radius: 12px;
    overflow: hidden;
    background: linear-gradient(90deg, var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
    box-shadow: 0 0 10px -1px var(--dl-glow);
  }
  .busy {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--dl-busy);
  }
  .event {
    position: absolute;
    top: 1px;
    bottom: 1px;
    box-sizing: border-box;
    border: 2px solid var(--sx-ink);
    border-radius: 8px;
    background: var(--sx-bg);
    transition: box-shadow 0.15s;
  }
  .bar:hover .event,
  .held .event {
    box-shadow: 0 0 0 4px var(--dl-glow);
  }
  .hours {
    position: relative;
    height: 18px;
    margin-top: 2px;
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .hours span {
    position: absolute;
    transform: translateX(-50%);
  }
  .hours span:first-child {
    transform: none;
  }
  .hours span:last-child {
    transform: translateX(-100%);
  }
</style>
