<script lang="ts">
  // The chip on an event (app-beschreibung.md §3): Daylet has something to offer here. Dashed, it asks
  // (which type, free or away, which preparations) and takes all answers at once; filled, it offers
  // what goes with the event. The menu opens at the chip; letters choose in it, ↑/↓ move, Esc closes.
  import { tick, untrack } from "svelte";
  import { openPlace } from "../backend";
  import type { Desk } from "../desk.svelte";
  import type { Chip } from "../types";
  import { chipLabel, chipWhen, dayAndMonth, duringCount, leadLabel, reason } from "../words";
  import AbsenceToggles from "./AbsenceToggles.svelte";

  let { chip, today, desk }: { chip: Chip; today: string; desk: Desk } = $props();

  let shown = $state(false);
  let listed = $state(false);
  let button: HTMLButtonElement;
  let panel = $state<HTMLElement>();
  let at = $state({ left: 0, top: 0 });

  // what is chosen before *Stimmt so*; nothing about free and away beforehand
  let free = $state(false);
  let away = $state(false);
  let chosen = $state<boolean[]>([]);

  const typed = $derived(chip.typeName !== null);

  async function show(): Promise<void> {
    if (shown) return close();
    untrack(() => {
      [free, away] = [!!chip.span?.free, !!chip.span?.away];
      chosen = chip.preparations.map(() => true);
      listed = false;
    });
    shown = true;
    await tick();
    place();
    panel?.querySelector<HTMLElement>("button")?.focus({ preventScroll: true });
  }

  /** Below the chip, above it where there is no room, always inside the window. */
  function place(): void {
    if (!panel) return;
    const [c, p] = [button.getBoundingClientRect(), panel.getBoundingClientRect()];
    const below = c.bottom + 4;
    const top = below + p.height > window.innerHeight - 6 ? c.top - p.height - 4 : below;
    at = {
      left: Math.max(6, Math.min(c.left, window.innerWidth - p.width - 6)),
      top: Math.max(6, Math.min(top, window.innerHeight - p.height - 6)),
    };
  }

  /** Free and away of a settled chip count when the menu goes, as one change. */
  function hide(): void {
    if (!shown) return;
    shown = false;
    const span = chip.span;
    if (!chip.open && span && (free !== span.free || away !== span.away)) void desk.answer(span, free, away);
  }

  function close(): void {
    hide();
    button?.focus({ preventScroll: true });
  }

  function answer(fits: boolean): void {
    shown = false;
    button.focus({ preventScroll: true });
    void desk.answerChip(chip, { fits, free, away, chosen: chosen.flatMap((on, i) => (on ? [i] : [])) });
  }

  interface Act {
    key: string;
    label: string;
    run: () => void;
    expands?: boolean;
  }

  const acts = $derived.by(() => {
    const all: Act[] = [];
    if (chip.actions.includes("during"))
      all.push({
        key: "l",
        label: duringCount(chip.during.length),
        expands: true,
        run: () => {
          listed = !listed && chip.during.length > 0;
          void tick().then(place);
        },
      });
    if (chip.actions.includes("route")) all.push({ key: "r", label: "Route", run: () => void openPlace(chip.place) });
    if (chip.actions.includes("celebrate"))
      all.push({ key: "f", label: "Zeit zum Feiern finden", run: () => desk.ways.celebrate(chip.date) });
    if (chip.actions.includes("resting") && desk.ways.calendars)
      all.push({ key: "k", label: "Kalender, die dann ruhen", run: desk.ways.calendars });
    return all;
  });

  function run(a: Act): void {
    if (!a.expands) close();
    a.run();
  }

  function onkeydown(e: KeyboardEvent): void {
    // the keys of the window behind do not count meanwhile
    e.stopPropagation();
    const all = [...(panel?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];
    const i = all.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "Escape") close();
    else if (e.key === "ArrowDown" || e.key === "ArrowUp")
      all[(i + (e.key === "ArrowDown" ? 1 : -1) + all.length) % all.length]?.focus();
    else if (e.key === "Tab") {
      all[(i + (e.shiftKey ? -1 : 1) + all.length) % all.length]?.focus();
    } else {
      const a = !chip.open && !e.ctrlKey && !e.altKey && !e.metaKey && acts.find((x) => x.key === e.key);
      if (!a) return;
      run(a);
    }
    e.preventDefault();
  }

  function onoutside(e: Event): void {
    if (!shown) return;
    const t = e.target as Node;
    if (!panel?.contains(t) && !button.contains(t)) hide();
  }
</script>

<svelte:window onpointerdowncapture={onoutside} onwheelcapture={onoutside} onblur={hide} onresize={hide} />

<button
  class="chip"
  class:open={chip.open}
  aria-haspopup="dialog"
  aria-expanded={shown}
  title={chip.open ? "Daylet fragt nach (Leertaste)" : "Was hier hilft (Leertaste)"}
  bind:this={button}
  onclick={show}
>
  {chipLabel(chip)}
  <svg viewBox="0 0 12 8" aria-hidden="true"><path d="M2 2l4 4 4-4" /></svg>
</button>

{#if shown}
  <div
    class="panel"
    role="dialog"
    aria-label={`${chip.title}: ${chipLabel(chip)}`}
    tabindex="-1"
    bind:this={panel}
    style:left={`${at.left}px`}
    style:top={`${at.top}px`}
    {onkeydown}
  >
    <p class="why">
      {chipWhen(chip, today)}{#if chip.open && chip.reason}{" · "}{reason(chip.reason)}{/if}
    </p>
    {#if chip.span}
      <AbsenceToggles {free} {away} onchange={(f, a) => ([free, away] = [f, a])} />
    {/if}
    {#if chip.open}
      {#if chip.preparations.length}
        <h3>Vorher zu tun</h3>
        {#each chip.preparations as p, i (i)}
          <button
            class="item"
            class:on={chosen[i]}
            role="checkbox"
            aria-checked={chosen[i]}
            onclick={() => (chosen[i] = !chosen[i])}
          >
            <span class="box">{chosen[i] ? "✓" : ""}</span>
            <span>{p.title}</span>
            {#if p.lead !== "sameDay"}<span class="aside">{leadLabel(p.lead)}</span>{/if}
          </button>
        {/each}
      {/if}
      <div class="foot">
        {#if typed}
          <button class="quiet" onclick={() => answer(false)}>Passt nicht</button>
          <button class="fill" onclick={() => answer(true)}>Stimmt so</button>
        {:else}
          <button class={free || away ? "fill" : "quiet"} onclick={() => answer(false)}>
            {free || away ? "Fertig" : "Nichts davon"}
          </button>
        {/if}
      </div>
    {:else}
      {#if acts.length}
        <div class="acts" class:apart={chip.span}>
          {#each acts as a (a.key)}
            <button
              class="act"
              aria-expanded={a.expands ? listed : undefined}
              disabled={a.expands && !chip.during.length}
              onclick={() => run(a)}
            >
              <span>{a.label}</span>
              {#if !(a.expands && !chip.during.length)}<span class="aside">{a.key.toUpperCase()}</span>{/if}
            </button>
            {#if a.expands && listed}
              <div class="during">
                {#each chip.during as d (d.uid + d.date + (d.slot?.start ?? ""))}
                  <button
                    class="act"
                    onclick={() => {
                      close();
                      desk.openEvent(d);
                    }}
                  >
                    <span class="day">{dayAndMonth(d.date, today)}{d.slot ? `, ${d.slot.start}` : ""}</span>
                    <span>{d.title}</span>
                  </button>
                {/each}
              </div>
            {/if}
          {/each}
        </div>
      {/if}
      {#if typed}
        <div class="foot"><button class="quiet" onclick={() => answer(false)}>Passt nicht</button></div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px;
    border: 1px solid var(--dl-free);
    border-radius: 999px;
    background: color-mix(in srgb, var(--dl-free) 12%, var(--sx-bg));
    color: var(--sx-ink);
    font-size: 12.5px;
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }
  .chip:hover {
    background: color-mix(in srgb, var(--dl-free) 22%, var(--sx-bg));
  }
  .chip.open {
    border-style: dashed;
    border-color: var(--sx-ink-3);
    background: none;
    color: var(--sx-ink-2);
  }
  .chip.open:hover {
    background: var(--sx-hover);
  }
  .chip svg {
    width: 9px;
    height: 6px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
  }
  .panel {
    position: fixed;
    z-index: 40;
    box-sizing: border-box;
    width: min(320px, calc(100vw - 12px));
    max-height: calc(100vh - 12px);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px;
    background: var(--sx-overlay, var(--sx-raised));
    border: 1px solid var(--sx-overlay-line, var(--sx-line));
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
    color: var(--sx-ink);
    font-size: 14px;
    outline: none;
  }
  .why {
    margin: 0;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  h3 {
    margin: 4px 0 0;
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-ink-2);
  }
  .panel button {
    font: inherit;
  }
  .item,
  .act {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    margin: 0 -8px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink);
    text-align: left;
    cursor: pointer;
  }
  .item:hover,
  .act:not(:disabled):hover,
  .item:focus-visible,
  .act:focus-visible {
    background: var(--sx-overlay-hover, var(--sx-hover));
    outline: none;
  }
  .act:disabled {
    color: var(--sx-ink-2);
    cursor: default;
  }
  .box {
    flex: none;
    width: 16px;
    height: 16px;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--sx-line-strong);
    border-radius: 4px;
    font-size: 11px;
    color: var(--sx-on-accent);
  }
  .on .box {
    background: var(--sx-accent);
    border-color: var(--sx-accent);
  }
  .aside {
    margin-left: auto;
    flex: none;
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .acts,
  .during {
    display: flex;
    flex-direction: column;
  }
  .apart {
    padding-top: 6px;
    border-top: 1px solid var(--sx-line);
  }
  .during {
    max-height: 210px;
    overflow-y: auto;
    padding-left: 12px;
    font-size: 13px;
  }
  .during .act {
    margin: 0;
  }
  .day {
    flex: none;
    color: var(--sx-ink-2);
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }
  .quiet,
  .fill {
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m);
    font-weight: 600;
    cursor: pointer;
  }
  .panel .quiet,
  .panel .fill {
    font-weight: 600;
  }
  .quiet {
    background: none;
    color: var(--sx-ink-2);
  }
  .quiet:hover {
    background: var(--sx-hover);
  }
  .fill {
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
</style>
