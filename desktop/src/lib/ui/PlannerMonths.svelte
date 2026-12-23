<script lang="ts">
  // The horizon on the left of the planner: three months, each day an upright sun bar from seven to
  // ten with its appointments as dark blocks. Days looked for shine, the others step back.
  import type { WeekDay } from "../types";
  import { dayOfMonth, month, shift, shiftMonth, weekend, weekNumber } from "../words";

  let {
    shown,
    days,
    today,
    selected,
    range,
    hit,
    dim,
    onselect,
    onopenday,
    onhover,
    onmenu,
  }: {
    /** The first of the first month. */
    shown: string;
    days: Record<string, WeekDay>;
    today: string;
    selected: string;
    /** First and last day on the time axis. */
    range: [string, string] | null;
    hit: (d: WeekDay) => boolean;
    dim: (d: WeekDay) => boolean;
    onselect: (date: string) => void;
    onopenday: (date: string) => void;
    onhover: (at: HTMLElement | null, date: string) => void;
    onmenu: (e: MouseEvent, date: string) => void;
  } = $props();

  const months = $derived(
    [0, 1, 2].map((by) => {
      const first = shiftMonth(shown, by);
      const [y, m] = first.split("-").map(Number);
      const monday = shift(first, -((new Date(y, m - 1, 1).getDay() + 6) % 7));
      const weeks = Array.from({ length: 6 }, (_, i) => shift(monday, i * 7)).filter(
        (w) => w < shiftMonth(first, 1) && shift(w, 6) >= first,
      );
      return { first, weeks };
    }),
  );
</script>

{#each months as m (m.first)}
  <section>
    <h2>{month(m.first)}</h2>
    {#each m.weeks as monday (monday)}
      <div class="week">
        <span class="kw">{weekNumber(monday)}</span>
        {#each Array.from({ length: 7 }, (_, i) => shift(monday, i)) as date (date)}
          {@const d = days[date]}
          {#if date.slice(0, 7) !== m.first.slice(0, 7)}
            <span class="day"></span>
          {:else}
            <button
              class="day"
              class:today={date === today}
              class:past={date < today}
              class:weekend={weekend(date)}
              class:selected={date === selected}
              class:seen={range && range[0] <= date && date <= range[1]}
              class:free={d?.free}
              class:hit={d && hit(d)}
              class:dim={d && dim(d)}
              aria-label={`${dayOfMonth(date)}. ${month(date)}`}
              onclick={() => onselect(date)}
              ondblclick={() => onopenday(date)}
              onpointerenter={(e) => onhover(e.currentTarget, date)}
              onpointerleave={() => onhover(null, date)}
              oncontextmenu={(e) => {
                e.preventDefault();
                onmenu(e, date);
              }}
            >
              <span class="num">{dayOfMonth(date)}</span>
              <span class="bar">
                {#if d}
                  {@const span = Math.max(1, d.sun.frameEnd - d.sun.frameStart)}
                  {#each d.sun.busy as [a, b] (a)}
                    <i
                      style:top={`${((a - d.sun.frameStart) / span) * 100}%`}
                      style:height={`max(2px, ${((b - a) / span) * 100}%)`}
                    ></i>
                  {/each}
                {/if}
              </span>
              {#if d && d.open > 0 && date >= today}<i class="shadow"></i>{/if}
            </button>
          {/if}
        {/each}
      </div>
    {/each}
  </section>
{/each}

<style>
  h2 {
    margin: 10px 0 2px 22px;
    font-size: 13px;
    font-weight: 700;
    color: var(--sx-accent-ink);
  }
  .week {
    display: flex;
    align-items: stretch;
  }
  .kw {
    flex: none;
    width: 22px;
    align-self: center;
    font-size: 10px;
    color: var(--sx-ink-3);
    text-align: center;
  }
  .day {
    position: relative;
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    padding: 2px 3px 3px;
    border: 0;
    background: none;
  }
  button.day {
    cursor: pointer;
  }
  .day.seen {
    background: var(--sx-hover);
  }
  button.day:hover .bar,
  .selected .bar {
    outline: 2px solid var(--sx-ink-2);
    outline-offset: 0;
  }
  .selected .bar {
    outline-color: var(--sx-ink);
  }
  .num {
    font-size: 11px;
    line-height: 15px;
    padding: 0 4px;
    border-radius: 999px;
  }
  .weekend .num,
  .hit .num {
    color: var(--sx-accent-ink);
  }
  .today .num {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    font-weight: 700;
  }
  .past {
    opacity: 0.5;
  }
  .day.dim {
    opacity: 0.3;
  }
  .bar {
    position: relative;
    width: 100%;
    height: 26px;
    overflow: hidden;
    border-radius: 5px;
    background: var(--sx-accent-soft);
  }
  .past .bar {
    background: var(--sx-line);
  }
  .free .bar {
    background: color-mix(in srgb, var(--dl-free) 26%, var(--sx-bg));
  }
  .hit .bar {
    background: linear-gradient(var(--sx-accent), var(--dl-noon) 50%, var(--sx-accent));
  }
  .bar i {
    position: absolute;
    left: 0;
    right: 0;
    background: var(--dl-busy);
  }
  .shadow {
    position: absolute;
    top: 3px;
    right: 3px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--dl-shadow);
  }
</style>
