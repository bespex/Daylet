<script lang="ts" module>
  import type { DayEvent } from "../planner";

  /** An appointment let go somewhere else: `days` later, at `from` (HH:MM; null: at its own time). */
  export interface Drop {
    event: DayEvent;
    /** The day it was taken from. */
    date: string;
    days: number;
    from: string | null;
  }
</script>

<script lang="ts">
  // The middle of the planner: one, three or seven days side by side over 24 hours, whole days above.
  // The frame of the day lies in the light, a day off in its own colour; the window looked for shines
  // where it is free. An appointment is dragged to another time or day; Esc lets it go where it was.
  import { onMount } from "svelte";
  import { DAY, blocks, eventsOf, refOf, snap } from "../planner";
  import type { WeekDay } from "../types";
  import { clockOf, dayOfMonth, longDay, minuteOf, weekday, weekend } from "../words";
  import type { EventRef } from "./DayList.svelte";

  let {
    days,
    today,
    nowMinutes,
    selected,
    picked,
    window: looked,
    hit,
    dim,
    onselect,
    onopenday,
    onopen,
    ondrop,
    ondaymenu,
    oneventmenu,
  }: {
    days: WeekDay[];
    today: string;
    nowMinutes: number;
    selected: string;
    /** The appointment chosen with the keyboard. */
    picked: { uid: string; date: string } | null;
    /** The window looked for, in minutes. */
    window: [number, number] | null;
    hit: (d: WeekDay) => boolean;
    dim: (d: WeekDay) => boolean;
    onselect: (date: string) => void;
    onopenday: (date: string) => void;
    onopen: (e: EventRef) => void;
    ondrop: (d: Drop) => void;
    /** The right mouse button on a day, at a time of it (HH:MM) or on its head. */
    ondaymenu: (e: MouseEvent, date: string, at: string | null) => void;
    oneventmenu: (e: MouseEvent, ref: EventRef) => void;
  } = $props();

  const HOUR = 46;
  const px = (minutes: number) => (minutes / 60) * HOUR;

  let scroller: HTMLElement;
  let columns = $state<HTMLElement[]>([]);
  const whole = $derived(days.map((d) => eventsOf(d).filter((e) => !e.slot)));

  onMount(() => {
    // the morning first, the night is a scroll away
    scroller.scrollTop = px((days[0]?.sun.frameStart ?? 420) - 20);
    return () => end();
  });

  // the appointment chosen with the keyboard comes into view
  $effect(() => {
    if (!picked) return;
    scroller
      .querySelector(`[data-event="${CSS.escape(`${picked.uid} ${picked.date}`)}"]`)
      ?.scrollIntoView({ block: "nearest" });
  });

  // ---- dragging ----------------------------------------------------------------------------------

  interface Drag {
    event: DayEvent;
    column: number;
    /** From its start to the pointer; null: a whole day, only its day changes. */
    grip: number | null;
    length: number;
    x: number;
    y: number;
    /** It has really been moved, not only clicked. */
    going: boolean;
    to: number;
    from: number;
  }
  let drag = $state<Drag | null>(null);
  /** The click after letting go belongs to the drag. */
  let justDropped = false;

  function take(e: PointerEvent, event: DayEvent, column: number, block?: { from: number; until: number }): void {
    // a later day of a timed entry only shows where it goes on
    const goesOn = !!event.date && event.date < days[column].date;
    if (e.button !== 0 || !event.calendar || (event.slot && goesOn)) return;
    const from = block?.from ?? 0;
    const grip = block ? minuteAt(e.clientY, column) - from : null;
    const length = block ? block.until - from : 0;
    drag = { event, column, grip, length, x: e.clientX, y: e.clientY, going: false, to: column, from };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", drop);
    window.addEventListener("pointercancel", end);
    window.addEventListener("keydown", cancel, true);
  }

  function minuteAt(y: number, column: number): number {
    return ((y - columns[column].getBoundingClientRect().top) / HOUR) * 60;
  }

  function move(e: PointerEvent): void {
    if (!drag) return;
    if (!drag.going && Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 5) return;
    drag.going = true;
    const over = columns.findIndex((c) => c && e.clientX < c.getBoundingClientRect().right);
    drag.to = over < 0 ? days.length - 1 : over;
    if (drag.grip === null) return;
    const box = scroller.getBoundingClientRect();
    if (e.clientY < box.top + 24) scroller.scrollTop -= 12;
    else if (e.clientY > box.bottom - 24) scroller.scrollTop += 12;
    drag.from = snap(minuteAt(e.clientY, drag.to) - drag.grip);
  }

  function drop(): void {
    const d = drag;
    end();
    if (!d?.going) return;
    justDropped = true;
    setTimeout(() => (justDropped = false));
    const from = d.grip !== null && d.from !== minuteOf(d.event.slot!.start) ? clockOf(d.from) : null;
    if (d.to === d.column && from === null) return;
    ondrop({ event: d.event, date: days[d.column].date, days: d.to - d.column, from });
  }

  function end(): void {
    drag = null;
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", drop);
    window.removeEventListener("pointercancel", end);
    window.removeEventListener("keydown", cancel, true);
  }

  function cancel(e: KeyboardEvent): void {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    end();
  }

  const held = (e: DayEvent, column: number) => !!drag?.going && drag.event.uid === e.uid && drag.column === column;

  function click(ref: EventRef, date: string): void {
    if (justDropped) return;
    onselect(date);
    onopen(ref);
  }

  function menuAt(e: MouseEvent, date: string, column: number): void {
    e.preventDefault();
    ondaymenu(e, date, clockOf(snap(Math.floor(minuteAt(e.clientY, column) / 30) * 30)));
  }
</script>

{#snippet wholeDay(e: DayEvent, d: WeekDay, i: number, ghost: boolean)}
  {@const ref = refOf(e, d.date)}
  <button
    class="whole"
    class:free={d.free}
    class:held={!ghost && held(e, i)}
    class:ghost
    class:picked={picked?.uid === e.uid && picked.date === d.date}
    style:--c={e.color ?? "var(--sx-accent)"}
    title={e.title}
    onpointerdown={(p) => take(p, e, i)}
    onclick={() => click(ref, d.date)}
    oncontextmenu={(m) => {
      m.preventDefault();
      m.stopPropagation();
      oneventmenu(m, ref);
    }}
  >
    {e.title}
  </button>
{/snippet}

<div class="axis" class:dragging={drag?.going}>
  <div class="heads">
    <span class="hours"></span>
    {#each days as d, i (d.date)}
      <div class="head" class:selected={d.date === selected} class:dim={dim(d)}>
        <button
          class="name"
          class:today={d.date === today}
          class:weekend={weekend(d.date)}
          class:past={d.date < today}
          title={`${longDay(d.date, today)}${d.free ? ", frei" : ""}`}
          onclick={() => onselect(d.date)}
          ondblclick={() => onopenday(d.date)}
          oncontextmenu={(e) => {
            e.preventDefault();
            ondaymenu(e, d.date, null);
          }}
        >
          <span class="wd">{weekday(d.date)}</span>
          <span class="num">{dayOfMonth(d.date)}</span>
          {#if d.free}<i class="off">frei</i>{/if}
          {#if d.open > 0 && d.date >= today}<i class="shadow"></i>{/if}
        </button>
        {#each whole[i] as e, n (n)}{@render wholeDay(e, d, i, false)}{/each}
        {#if drag?.going && drag.grip === null && drag.to === i && drag.column !== i}
          {@render wholeDay(drag.event, d, i, true)}
        {/if}
      </div>
    {/each}
  </div>

  <div class="scroll" bind:this={scroller}>
    <div class="grid" style:height={`${px(DAY)}px`}>
      <div class="hours">
        {#each Array.from({ length: 23 }, (_, h) => h + 1) as h (h)}
          <span style:top={`${px(h * 60)}px`}>{String(h).padStart(2, "0")}</span>
        {/each}
      </div>
      {#each days as d, i (d.date)}
        <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
        <div
          class="day"
          class:selected={d.date === selected}
          class:free={d.free}
          class:past={d.date < today}
          class:dim={dim(d)}
          style:--hour={`${HOUR}px`}
          bind:this={columns[i]}
          onclick={(e) => e.target === e.currentTarget && onselect(d.date)}
          oncontextmenu={(e) => menuAt(e, d.date, i)}
        >
          <span
            class="light"
            style:top={`${px(d.sun.frameStart)}px`}
            style:height={`${px(d.sun.frameEnd - d.sun.frameStart)}px`}
          ></span>
          <span class="lines"></span>
          {#if looked && hit(d)}
            <span class="hit" style:top={`${px(looked[0])}px`} style:height={`${px(looked[1] - looked[0])}px`}></span>
          {/if}
          {#each blocks(d) as b (`${b.event.uid} ${b.from} ${b.lane}`)}
            {@const e = b.event}
            {@const ref = refOf(e, d.date)}
            <button
              class="event"
              class:past={e.past}
              class:paused={e.paused}
              class:held={held(e, i)}
              class:low={b.until - b.from < 75}
              class:short={b.until - b.from < 45}
              class:picked={picked?.uid === e.uid && picked.date === d.date}
              data-event={`${e.uid} ${d.date}`}
              style:--c={e.color ?? (e.birthday ? "var(--sx-accent)" : "var(--dl-busy)")}
              style:top={`${px(b.from)}px`}
              style:height={`${px(b.until - b.from) - 2}px`}
              style:left={`calc(${(b.lane / b.lanes) * 100}% + 2px)`}
              style:width={`calc(${100 / b.lanes}% - 5px)`}
              title={`${e.slot!.start}–${e.slot!.end} ${e.title}${e.paused ? " (pausiert, du hast frei)" : ""}`}
              onpointerdown={(p) => take(p, e, i, b)}
              onclick={() => click(ref, d.date)}
              oncontextmenu={(m) => {
                m.preventDefault();
                m.stopPropagation();
                oneventmenu(m, ref);
              }}
            >
              <span class="title">{e.title}</span>
              <span class="time">{e.slot!.start}–{e.slot!.end}</span>
            </button>
          {/each}
          {#if drag?.going && drag.grip !== null && drag.to === i}
            <div
              class="event ghost"
              style:--c={drag.event.color ?? "var(--dl-busy)"}
              style:top={`${px(drag.from)}px`}
              style:height={`${px(Math.min(drag.length, DAY - drag.from)) - 2}px`}
            >
              <span class="title">{drag.event.title}</span>
              <span class="time">{weekday(d.date)} {clockOf(drag.from)}</span>
            </div>
          {/if}
          {#if d.date === today}<span class="now" style:top={`${px(nowMinutes)}px`}></span>{/if}
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .axis {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .dragging,
  .dragging :global(*) {
    cursor: grabbing !important;
  }
  .heads,
  .grid {
    display: flex;
    gap: 6px;
    padding: 0 8px 0 0;
  }
  .heads {
    max-height: 40%;
    overflow-y: auto;
    /* the columns below stand beside a scroll bar */
    scrollbar-gutter: stable;
    padding-top: 6px;
    padding-bottom: 6px;
    border-bottom: 1px solid var(--sx-line);
  }
  .hours {
    position: relative;
    flex: none;
    width: 34px;
  }
  .hours span {
    position: absolute;
    right: 2px;
    transform: translateY(-50%);
    font-size: 10.5px;
    color: var(--sx-ink-3);
  }
  .head {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .dim {
    opacity: 0.34;
  }
  .name {
    position: relative;
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 6px;
    padding: 4px 2px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .name:hover {
    background: var(--sx-hover);
  }
  .selected .name {
    background: var(--sx-accent-soft);
  }
  .wd {
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .num {
    font-size: 17px;
    font-weight: 600;
  }
  .past .num {
    color: var(--sx-ink-3);
  }
  .weekend .wd,
  .today .wd,
  .today .num {
    color: var(--sx-accent-ink);
    font-weight: 700;
  }
  .off {
    font-style: normal;
    font-size: 11px;
    color: var(--dl-free);
  }
  .shadow {
    align-self: center;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--dl-shadow);
  }
  .whole {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    text-align: left;
    padding: 2px 6px;
    border: 1px solid var(--sx-line);
    border-left: 3px solid var(--c);
    border-radius: var(--sx-radius-s, 5px);
    background: var(--sx-raised);
    font-size: 11.5px;
    cursor: pointer;
  }
  .whole.free {
    border-color: color-mix(in srgb, var(--dl-free) 45%, transparent);
    background: color-mix(in srgb, var(--dl-free) 16%, var(--sx-raised));
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .day {
    position: relative;
    flex: 1;
    min-width: 0;
    border: 1px solid var(--sx-line);
    border-width: 0 1px;
    box-sizing: border-box;
  }
  .day.selected {
    border-color: var(--sx-accent);
  }
  .light,
  .lines,
  .hit,
  .now {
    position: absolute;
    left: 0;
    right: 0;
    pointer-events: none;
  }
  .light {
    background: color-mix(in srgb, var(--sx-accent-soft) 60%, var(--sx-bg));
  }
  .free .light {
    background: color-mix(in srgb, var(--dl-free) 14%, var(--sx-bg));
  }
  .past .light {
    background: color-mix(in srgb, var(--sx-line) 40%, var(--sx-bg));
  }
  .lines {
    inset: 0;
    background: repeating-linear-gradient(
      to bottom,
      transparent 0,
      transparent calc(var(--hour) - 1px),
      color-mix(in srgb, var(--sx-line) 75%, transparent) calc(var(--hour) - 1px),
      color-mix(in srgb, var(--sx-line) 75%, transparent) var(--hour)
    );
  }
  .hit {
    box-sizing: border-box;
    border: 1.5px dashed var(--sx-accent);
    border-width: 1.5px 0;
    background: linear-gradient(
      color-mix(in srgb, var(--sx-accent) 26%, transparent),
      color-mix(in srgb, var(--dl-noon) 36%, transparent)
    );
  }
  .now {
    height: 0;
    border-top: 2px solid var(--sx-ink);
  }
  .now::before {
    content: "";
    position: absolute;
    left: -3px;
    top: -5px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--sx-ink);
  }
  .event {
    position: absolute;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-sizing: border-box;
    padding: 3px 6px;
    border: 1px solid var(--sx-line);
    border-left: 3px solid var(--c);
    border-radius: var(--sx-radius-s, 5px);
    background: var(--sx-raised);
    text-align: left;
    font-size: 12px;
    line-height: 1.25;
    cursor: pointer;
    touch-action: none;
  }
  .event:hover,
  .whole:hover {
    background: color-mix(in srgb, var(--c) 10%, var(--sx-raised));
  }
  .event.short {
    padding-top: 1px;
  }
  .event .title {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .event.low .title {
    flex: none;
    white-space: nowrap;
  }
  /* no room for both: the times are where it stands, and in its tooltip */
  .event.short .time {
    display: none;
  }
  .event .time {
    font-size: 11px;
    color: var(--sx-ink-2);
    white-space: nowrap;
  }
  .event.past {
    color: var(--sx-ink-2);
  }
  .event.paused {
    opacity: 0.5;
  }
  .event.paused .title {
    text-decoration: line-through;
  }
  .picked {
    outline: 2px solid var(--sx-accent);
    outline-offset: 0;
  }
  .held {
    opacity: 0.35;
  }
  .ghost {
    left: 2px;
    right: 3px;
    z-index: 3;
    border-color: var(--sx-accent);
    box-shadow: var(--sx-shadow-2);
    pointer-events: none;
  }
</style>
