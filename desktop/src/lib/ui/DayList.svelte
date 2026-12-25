<script lang="ts" module>
  /** An event as the list knows it, to open its sheet or act on it. */
  export interface EventRef {
    uid: string;
    date: string;
    title: string;
    calendar: string | null;
    slot: { start: string; end: string } | null;
  }
</script>

<script lang="ts">
  // The day, as on the phone (App.kt, DayList): the appointments with until when and where below the
  // title, the chip of those Daylet has something for and their preparations under them, what is due today for a later event on
  // its own, then *Voraus* with the day in the column of the times. A click on an appointment shows
  // it. The desktop adds what a mouse offers: actions on hover (+ for a preparation, ↑/↓) and the same
  // and more in the menu of the right mouse button.
  import type { Chip, Day, Lead, Lost, PartOfDay } from "../types";
  import type { SheetStart } from "./EventSheet.svelte";
  import { below, dayAndMonth, dayName, dayOfMonth, hint, phaseCalm, phaseFree, shift, weekday } from "../words";
  import type { Desk } from "../desk.svelte";
  import ContextMenu, { type MenuItem } from "./ContextMenu.svelte";
  import EventChip from "./EventChip.svelte";
  import LeadChips from "./LeadChips.svelte";
  import LostCard from "./LostCard.svelte";
  import PrepRow from "./PrepRow.svelte";

  let {
    day,
    desk,
    ontoggle,
    onintend,
    onadd,
    onprep,
    onsettle,
    onlearn,
    onselect,
    onopen,
    onconnect,
    phase = null,
  }: {
    day: Day;
    /** Zoom level T: only this part of the day, with its free stretches. */
    phase?: PartOfDay | null;
    /** What the chips of the events do. */
    desk: Desk;
    ontoggle: (id: string) => void;
    onintend: (id: string, date: string | null) => void;
    onadd: (uid: string, date: string, title: string, lead: Lead) => Promise<void>;
    /** Show a preparation. */
    onprep: (id: string) => void;
    /** Preparations whose event left its day: to another one, or away (null). */
    onsettle: (lost: Lost, to: string | null) => void;
    onlearn: (uid: string, date: string, title: string) => void;
    onselect: (date: string) => void;
    /** Show an event, or go to a step of its sheet at once; null while the sheet cannot show it. */
    onopen: ((e: EventRef, step?: SheetStart) => void) | null;
    onconnect: () => void;
  } = $props();

  /** The column of the times; the boxes of preparations of their own stand in it. */
  const TIME = 64;

  const viewedName = $derived(dayName(day.date, day.today));
  // a preparation stands under its event; one for a later day stands for itself
  const own = $derived(
    day.due.filter((d) => d.eventDate === day.date && day.agenda.some((a) => a.uid && a.uid === d.uid)),
  );
  const others = $derived(phase ? [] : day.due.filter((d) => !own.includes(d)));
  const ahead = $derived(phase ? [] : day.ahead);
  const free = $derived(day.phases?.find((p) => p.kind === phase));
  const shown = (a: Day["agenda"][number]) => !phase || (a.phase ?? "morning") === phase;

  /** The event a preparation is being added to: `uid date`. */
  let adding = $state<string | null>(null);
  let draft = $state("");
  let lead = $state<Lead>("sameDay");
  let menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);

  function startAdding(uid: string, date: string): void {
    adding = `${uid} ${date}`;
    draft = "";
    lead = "sameDay";
  }

  async function add(uid: string, date: string, e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const title = draft.trim();
    if (!title) return;
    await onadd(uid, date, title, lead);
    draft = "";
    // the field stays for the next one; Esc or a click elsewhere closes it
  }

  function onAddKey(e: KeyboardEvent): void {
    if (e.key === "Escape") {
      e.stopPropagation();
      adding = null;
    }
  }

  function openMenu(e: MouseEvent, items: MenuItem[]): void {
    menu = { x: e.clientX, y: e.clientY, items };
  }

  function eventMenu(e: MouseEvent, ev: EventRef, learn = false): void {
    const items: MenuItem[] = [];
    if (onopen) {
      items.push({ label: "Termin ansehen", keys: "Klick", act: () => onopen!(ev) });
      if (ev.calendar)
        items.push(
          { label: "Verschieben", act: () => onopen!(ev, "move") },
          { label: "Bearbeiten", act: () => onopen!(ev, "edit") },
          { label: "Löschen", act: () => onopen!(ev, "delete") },
          null,
        );
    }
    if (mayPrepare(ev)) items.push({ label: "Vorbereitung hinzufügen", act: () => startAdding(ev.uid, ev.date) });
    if (ev.date !== day.date)
      items.push({ label: `Zum ${dayAndMonth(ev.date, day.today)}`, act: () => onselect(ev.date) });
    if (learn)
      items.push(null, { label: `Als Typ „${ev.title}“ merken`, act: () => onlearn(ev.uid, ev.date, ev.title) });
    openMenu(e, items);
  }

  function prepMenu(
    e: MouseEvent,
    p: { id: string; done: boolean },
    event: { title: string; date: string },
    move: { up?: string; down?: boolean },
  ): void {
    const items: MenuItem[] = [
      { label: "Vorbereitung ansehen", keys: "Klick", act: () => onprep(p.id) },
      { label: p.done ? "Wieder offen" : "Erledigt", act: () => ontoggle(p.id) },
    ];
    if (move.up && !p.done) items.push({ label: `Für ${move.up} vornehmen`, act: () => onintend(p.id, day.date) });
    if (move.down) items.push({ label: "Zurück nach Voraus", act: () => onintend(p.id, null) });
    if (event.date !== day.date)
      items.push(null, {
        label: `Zu „${event.title}“, ${dayAndMonth(event.date, day.today)}`,
        quiet: true,
        act: () => onselect(event.date),
      });
    openMenu(e, items);
  }

  /** Not for an event already under way for days: what is to be done before it is over. */
  function mayPrepare(ev: EventRef): boolean {
    return ev.date >= day.date || ev.date >= day.today;
  }

  let list: HTMLElement;

  /** ↑/↓: the focus on the event before or after; the first or last one if it is elsewhere. */
  export function step(by: number): void {
    const rows = [...list.querySelectorAll<HTMLElement>(".event-row")];
    const at = rows.indexOf(document.activeElement as HTMLElement);
    rows[at < 0 ? (by > 0 ? 0 : rows.length - 1) : (at + by + rows.length) % rows.length]?.focus();
  }

  /** The menu of an event's chip; false if it has none. */
  export function openChip(uid: string, date: string): boolean {
    const chip = list.querySelector<HTMLElement>(`[data-chip="${CSS.escape(`${uid} ${date}`)}"] button`);
    chip?.scrollIntoView({ block: "nearest" });
    chip?.click();
    return !!chip;
  }

  /** The space bar on an event opens its chip; Enter shows the event. */
  function onRowKey(e: KeyboardEvent): void {
    if (e.key !== " " || !(e.target as HTMLElement).matches(".event-row")) return;
    const entry = (e.target as HTMLElement).closest<HTMLElement>("[data-entry]")?.dataset.entry ?? "";
    const cut = entry.lastIndexOf(" ");
    if (openChip(entry.slice(0, cut), entry.slice(cut + 1))) e.preventDefault();
  }

  function open(ev: EventRef): void {
    if (onopen) onopen(ev);
    else if (ev.date !== day.date) onselect(ev.date);
  }

  /** "Do 17." for *Voraus*; "morgen" and "Do 17. Dez" behind a preparation of its own. */
  function whenOf(date: string): string {
    return date === shift(day.today, 1) ? "morgen" : dayAndMonth(date, day.today);
  }
</script>

{#snippet island(gap: { from: number; until: number }, last: boolean)}
  {@const [bold, rest] = phaseFree(phase!, gap.from, gap.until, last)}
  <p class="island"><span aria-hidden="true">{phase === "evening" ? "☾" : "☀"}</span> <b>{bold}</b> · {rest}</p>
{/snippet}

{#snippet chipOf(chip: Chip | null | undefined, faded: boolean)}
  {#if chip}
    <div class="chip-row" class:faded data-chip={`${chip.uid} ${chip.date}`} style:margin-left={`${TIME}px`}>
      <EventChip {chip} today={day.today} {desk} />
    </div>
  {/if}
{/snippet}

{#snippet addRow(uid: string, date: string)}
  {#if adding === `${uid} ${date}`}
    <form class="add" style:margin-left={`${TIME}px`} onsubmit={(e) => add(uid, date, e)}>
      <!-- svelte-ignore a11y_autofocus -->
      <input
        placeholder="Neue Vorbereitung …"
        bind:value={draft}
        autofocus
        onkeydown={onAddKey}
        onblur={() => !draft && (adding = null)}
      />
      <button type="submit" class="fill" disabled={!draft.trim()}>Dazu</button>
      {#if date > day.today}<div class="leads"><LeadChips {lead} onpick={(l) => (lead = l)} /></div>{/if}
    </form>
  {/if}
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="list" bind:this={list} onkeydown={onRowKey}>
  {#if phase}
    {#if free?.calm}
      {@const [title, text] = phaseCalm(phase)}
      <div class="calm"><strong>{title}</strong><span>{text}</span></div>
    {/if}
  {:else if day.lost}
    {@const l = day.lost}
    <div class="card"><LostCard lost={l} today={day.today} onanswer={(to) => onsettle(l, to)} /></div>
  {/if}

  {#each day.agenda as a, i (i)}
    {@const ev = {
      uid: a.uid ?? "",
      date: a.date ?? day.date,
      title: a.title,
      calendar: a.calendar ?? null,
      slot: a.own === undefined ? a.slot : a.own,
    }}
    {@const text = below(a, day.today)}
    {@const gap = free?.gaps.find((g) => g.before === i)}
    {#if shown(a)}
      {#if gap}{@render island(gap, false)}{/if}
      <div
        class="event"
        class:past={a.past || a.paused}
        class:paused={a.paused}
        data-uid={a.uid}
        data-entry={`${a.uid} ${ev.date}`}
      >
        <button
          class="event-row"
          class:inert={!onopen}
          title={onopen ? "Termin ansehen" : undefined}
          onclick={() => onopen?.(ev)}
          oncontextmenu={(e) => {
            if (!a.uid) return;
            e.preventDefault();
            eventMenu(e, ev);
          }}
        >
          <span class="time" style:width={`${TIME}px`}>{a.slot?.start ?? ""}</span>
          <span class="what">
            <span class="title">{a.title}</span>
            {#if text}<span class="below">{text}</span>{/if}
          </span>
        </button>
        {#if a.uid && mayPrepare(ev)}
          <button
            class="plus"
            title="Vorbereitung hinzufügen"
            aria-label={`Vorbereitung für ${a.title}`}
            onclick={() => startAdding(ev.uid, ev.date)}
          >
            +
          </button>
        {/if}
      </div>
      {@render chipOf(a.chip, !!(a.past || a.paused))}
      {#if day.agenda.findIndex((x) => x.uid === a.uid) === i}
        {#each own.filter((d) => d.uid === a.uid) as p (p.id)}
          <div style:margin-left={`${TIME}px`}>
            <PrepRow
              title={p.title}
              done={p.done}
              box={30}
              ontoggle={() => ontoggle(p.id)}
              onopen={() => onprep(p.id)}
              onmenu={(e) => prepMenu(e, p, { title: a.title, date: day.date }, {})}
            />
          </div>
        {/each}
        {#if a.uid}{@render addRow(a.uid, ev.date)}{/if}
      {/if}
    {/if}
  {/each}

  {#if phase}
    {@const tail = free?.gaps.find((g) => g.before === null)}
    {#if tail}{@render island(tail, true)}{/if}
  {/if}

  {#each others as p (p.id)}
    {@const down = p.intended && p.eventDate !== day.date && !p.done}
    <PrepRow
      title={p.title}
      done={p.done}
      note={p.eventDate === day.date ? p.event : `${p.event}, ${whenOf(p.eventDate)}`}
      box={TIME}
      {down}
      ontoggle={() => ontoggle(p.id)}
      onopen={() => onprep(p.id)}
      ondown={() => onintend(p.id, null)}
      onmenu={(e) => prepMenu(e, p, { title: p.event, date: p.eventDate }, { down })}
    />
  {/each}

  {#if ahead.length}
    {#if day.agenda.length || others.length}<hr />{/if}
    <h2 class="zone">Voraus</h2>
  {/if}
  {#each ahead as g (g.uid + g.date)}
    {@const ev = { uid: g.uid, date: g.date, title: g.title, calendar: g.calendar ?? null, slot: g.slot }}
    <article class="group" class:clear={g.open === 0 && g.preparations.length > 0} data-entry={`${g.uid} ${g.date}`}>
      <div class="event" data-uid={g.uid}>
        <button
          class="event-row"
          title={onopen ? "Termin ansehen" : `Zu ${dayAndMonth(g.date, day.today)}`}
          onclick={() => open(ev)}
          oncontextmenu={(e) => {
            e.preventDefault();
            eventMenu(e, ev, g.learn && g.preparations.length > 0);
          }}
        >
          <span class="time day" style:width={`${TIME}px`}>{weekday(g.date)} {dayOfMonth(g.date)}.</span>
          <span class="what">
            <span class="title">{g.title}</span>
            {#if g.slot || g.away}<span class="below">
                {[g.slot?.start, g.away ? "während du weg bist" : null].filter(Boolean).join(" · ")}
              </span>{/if}
          </span>
        </button>
        <button
          class="plus"
          title="Vorbereitung hinzufügen"
          aria-label={`Vorbereitung für ${g.title}`}
          onclick={() => startAdding(g.uid, g.date)}
        >
          +
        </button>
      </div>
      {@render chipOf(g.chip, false)}
      <div style:margin-left={`${TIME}px`}>
        {#each g.preparations as p (p.id)}
          <PrepRow
            title={p.title}
            done={p.done}
            note={hint(p.hint, day.today)}
            noteAccent={p.hint.kind === "possible"}
            up={viewedName}
            box={30}
            ontoggle={() => ontoggle(p.id)}
            onopen={() => onprep(p.id)}
            onup={() => onintend(p.id, day.date)}
            onmenu={(e) => prepMenu(e, p, { title: g.title, date: g.date }, { up: viewedName })}
          />
        {/each}
        {#if g.learn && g.preparations.length > 0}
          <div class="learn">
            <span>Für jeden „{g.title}“ merken?</span>
            <button class="quiet" onclick={() => onlearn(g.uid, g.date, g.title)}>Als Typ merken</button>
          </div>
        {/if}
      </div>
      {@render addRow(g.uid, g.date)}
    </article>
  {/each}

  {#if day.source === "example"}
    <button class="status" onclick={onconnect}>Beispieldaten · noch kein Kalender verbunden</button>
  {/if}
</div>

{#if menu}
  <ContextMenu x={menu.x} y={menu.y} items={menu.items} onclose={() => (menu = null)} />
{/if}

<style>
  .list {
    display: flex;
    flex-direction: column;
    padding: 12px 10px 24px 16px;
  }
  .island {
    margin: 6px 6px 6px 0;
    padding: 9px 14px;
    border: 1px dashed color-mix(in srgb, var(--sx-accent-ink) 48%, transparent);
    border-radius: var(--sx-radius-l);
    background: color-mix(in srgb, var(--sx-accent-soft) 34%, transparent);
    color: var(--sx-ink-2);
  }
  .island b,
  .island span {
    color: var(--sx-ink);
  }
  .calm {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-right: 6px;
    padding: 26px 20px;
    border: 1px solid var(--sx-line);
    border-radius: 20px;
    background: var(--sx-raised);
    text-align: center;
    color: var(--sx-ink-2);
  }
  .calm strong {
    font-size: 16px;
    color: var(--sx-ink);
  }
  .card {
    margin: 0 6px 12px 0;
  }
  .chip-row {
    margin-bottom: 6px;
  }
  .paused .title {
    text-decoration: line-through;
  }
  .event {
    display: flex;
    align-items: center;
    border-radius: var(--sx-radius-m);
  }
  .event:hover {
    background: var(--sx-hover);
  }
  .event-row {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    padding: 8px 0;
    border: 0;
    background: none;
    text-align: left;
    cursor: pointer;
  }
  .event-row.inert {
    cursor: default;
  }
  .faded :global(.chip:not(:hover, :focus-visible, [aria-expanded="true"])) {
    opacity: 0.6;
  }
  .past .event-row {
    opacity: 0.5;
  }
  .time {
    flex: none;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
  .title {
    font-size: 14px;
    font-weight: 600;
  }
  .below {
    font-size: 12px;
    color: var(--sx-ink-3);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .plus {
    flex: none;
    width: 30px;
    height: 30px;
    margin-right: 4px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    color: var(--sx-ink-2);
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
    opacity: 0;
  }
  .event:hover .plus,
  .plus:focus-visible {
    opacity: 1;
  }
  .plus:hover {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
  }
  .leads {
    flex-basis: 100%;
  }
  .add {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin: 4px 6px 6px 0;
  }
  .add input {
    flex: 1;
    padding: 6px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 14px;
  }
  .add input:focus {
    outline: none;
    border-color: var(--sx-accent);
  }
  .fill {
    border: 0;
    padding: 4px 14px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font-weight: 600;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .fill:disabled {
    opacity: 0.5;
    cursor: default;
  }
  hr {
    margin: 14px 6px 0 0;
    border: 0;
    border-top: 1px solid var(--sx-line);
  }
  .zone {
    margin: 12px 0 4px;
    font-size: 13px;
    font-weight: 400;
    color: var(--sx-ink-3);
  }
  .group {
    padding: 2px 0;
  }
  .group.clear {
    opacity: 0.6;
  }
  .learn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 2px 6px 4px 0;
    font-size: 12.5px;
    color: var(--sx-ink-2);
  }
  .quiet {
    border: 0;
    background: none;
    padding: 4px 8px;
    border-radius: var(--sx-radius-m);
    color: var(--sx-accent-ink);
    font-weight: 600;
    cursor: pointer;
  }
  .quiet:hover {
    background: var(--sx-accent-soft);
  }
  .status {
    align-self: flex-start;
    margin-top: 20px;
    padding: 0;
    border: 0;
    background: none;
    font-size: 12.5px;
    color: var(--sx-ink-3);
    cursor: pointer;
  }
  .status:hover {
    color: var(--sx-ink);
    text-decoration: underline;
  }
  :global(.event.flash) {
    border-radius: var(--sx-radius-m);
    animation: flash 1.6s ease-out;
  }
  @keyframes flash {
    from {
      background: var(--sx-accent-soft);
    }
    to {
      background: transparent;
    }
  }
</style>
