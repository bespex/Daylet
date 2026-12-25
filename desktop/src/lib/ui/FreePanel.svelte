<script lang="ts">
  // *Frei* & *Andere fragen* in the desktop planner (T66, benutzerfuehrung.md#frei-am-handy):
  // find free stretches by part of day, duration and horizon; click to create an event, or collect
  // times to ask others, copy the text, record answers, and take the winning slot.
  import { answerRound, endRound, getFreeTimes, getRounds, putRound, reach } from "../backend";
  import type { Desk } from "../desk.svelte";
  import type { EventTime, FitKind, FreeTime, Round } from "../types";
  import { FITS, dayAndMonth, shift } from "../words";

  interface Props {
    today: string;
    startFrom: string;
    desk: Desk;
    onpick: (date: string, at: string | null) => void;
    onselect: (date: string) => void;
  }
  let { today, startFrom, desk, onpick, onselect }: Props = $props();

  const LENGTHS: [number, string][] = [
    [30, "30 Min"],
    [60, "1 Std"],
    [120, "2 Std"],
    [180, "3 Std"],
    [240, "4 Std"],
  ];
  const SPANS: [number, string][] = [
    [14, "2 Wochen"],
    [28, "4 Wochen"],
    [60, "2 Monate"],
  ];

  let windowKind = $state<FitKind>("evening");
  let length = $state(120);
  let days = $state(28);
  let openings = $state<FreeTime[]>([]);
  let rounds = $state<Round[]>([]);
  let loading = $state(false);
  let failed = $state("");

  // Collecting times for a new round (*Andere fragen*).
  let asking = $state(false);
  let chosen = $state<Record<string, EventTime>>({});
  let roundTitle = $state("");

  // Recording an answer in an existing round.
  let answeringId = $state<string | null>(null);
  let answerName = $state("");
  let answerSuits = $state<number[]>([]);

  function hhmm(minutes: number): string {
    const h = Math.floor(minutes / 60);
    const m = minutes % 60;
    return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}`;
  }

  function openingKey(o: FreeTime): string {
    return `${o.date}:${o.from}-${o.until}`;
  }

  function toOffer(o: FreeTime): EventTime {
    const endMin = o.allDay ? o.until : Math.min(o.from + length, o.until);
    return {
      first: o.date,
      last: o.date,
      from: hhmm(o.from),
      until: hhmm(endMin),
      allDay: o.allDay,
      minutes: o.allDay ? 0 : endMin - o.from,
    };
  }

  let seq = 0;
  async function load(): Promise<void> {
    const mine = ++seq;
    loading = true;
    failed = "";
    const from = startFrom >= today ? startFrom : today;
    void reach(shift(from, days));
    try {
      const [list, openRounds] = await Promise.all([getFreeTimes(from, days, windowKind, length), getRounds()]);
      if (mine !== seq) return;
      openings = list;
      rounds = openRounds;
    } catch (e) {
      if (mine === seq) failed = String(e);
    } finally {
      if (mine === seq) loading = false;
    }
  }

  $effect(() => {
    void [startFrom, windowKind, length, days];
    void load();
  });

  function toggleOffer(o: FreeTime): void {
    const k = openingKey(o);
    if (k in chosen) {
      const next = { ...chosen };
      delete next[k];
      chosen = next;
    } else {
      chosen = { ...chosen, [k]: toOffer(o) };
    }
  }

  const chosenList = $derived(
    Object.values(chosen).sort((a, b) => `${a.first}${a.from}`.localeCompare(`${b.first}${b.from}`)),
  );

  function shareText(title: string, offers: EventTime[]): string {
    const head = title.trim() ? `Wann passt es für ${title.trim()}?` : "Wann passt es euch?";
    const lines = offers.map((o) =>
      o.allDay
        ? `- ${dayAndMonth(o.first, today)} (ganztägig)`
        : `- ${dayAndMonth(o.first, today)}, ${o.from}–${o.until}`,
    );
    return [head, ...lines].join("\n");
  }

  async function copyText(text: string): Promise<void> {
    try {
      await navigator.clipboard.writeText(text);
      desk.show("Text in die Zwischenablage kopiert.");
    } catch {
      desk.show("Konnte nicht in die Zwischenablage kopieren.");
    }
  }

  async function createRound(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (chosenList.length === 0) return;
    const title = roundTitle.trim() || "Termin";
    failed = "";
    try {
      const saved = await putRound({
        id: "",
        title,
        offers: chosenList,
        answers: [],
        best: [],
        over: false,
      });
      await copyText(shareText(saved.title, saved.offers));
      chosen = {};
      roundTitle = "";
      asking = false;
      await load();
    } catch (err) {
      failed = String(err);
    }
  }

  function startAnswer(r: Round): void {
    answeringId = r.id;
    answerName = "";
    answerSuits = [];
  }

  function toggleSuit(idx: number): void {
    answerSuits = answerSuits.includes(idx) ? answerSuits.filter((i) => i !== idx) : [...answerSuits, idx];
  }

  async function submitAnswer(id: string, e: SubmitEvent): Promise<void> {
    e.preventDefault();
    const name = answerName.trim();
    if (!name) return;
    failed = "";
    try {
      await answerRound(id, name, answerSuits);
      answeringId = null;
      answerName = "";
      answerSuits = [];
      await load();
    } catch (err) {
      failed = String(err);
    }
  }

  async function closeRound(r: Round): Promise<void> {
    failed = "";
    try {
      await endRound(r.id);
      await load();
      desk.show(`Runde „${r.title}“ beendet.`, async () => {
        desk.toast = null;
        try {
          await putRound(r);
          await load();
        } catch (err) {
          failed = String(err);
        }
      });
    } catch (err) {
      failed = String(err);
    }
  }

  async function takeOffer(r: Round, o: EventTime): Promise<void> {
    onpick(o.first, o.allDay ? null : o.from);
    try {
      await endRound(r.id);
      await load();
    } catch {
      // keeping the round open if ending fails is harmless
    }
  }
</script>

<div class="free-panel">
  <section class="controls">
    <div class="row">
      <span class="label">Tageszeit</span>
      <div class="chips" role="group" aria-label="Tageszeit">
        {#each Object.entries(FITS) as [kind, label] (kind)}
          <button
            class="chip"
            class:on={windowKind === kind}
            aria-pressed={windowKind === kind}
            onclick={() => (windowKind = kind as FitKind)}
          >
            {label}
          </button>
        {/each}
      </div>
    </div>
    <div class="row">
      <span class="label">Dauer</span>
      <div class="chips" role="group" aria-label="Dauer">
        {#each LENGTHS as [mins, label] (mins)}
          <button
            class="chip"
            class:on={length === mins}
            aria-pressed={length === mins}
            onclick={() => (length = mins)}
          >
            {label}
          </button>
        {/each}
      </div>
    </div>
    <div class="row">
      <span class="label">Zeitraum</span>
      <div class="chips" role="group" aria-label="Zeitraum">
        {#each SPANS as [d, label] (d)}
          <button class="chip" class:on={days === d} aria-pressed={days === d} onclick={() => (days = d)}>
            {label}
          </button>
        {/each}
      </div>
      <button
        class="chip ask-toggle"
        class:on={asking}
        onclick={() => {
          asking = !asking;
          if (!asking) chosen = {};
        }}
      >
        {asking ? "Auswahl abbrechen" : "Andere fragen"}
      </button>
    </div>
  </section>

  {#if failed}
    <p class="bad" role="alert">{failed}</p>
  {/if}

  {#if asking}
    <form class="ask-bar" onsubmit={createRound}>
      <input bind:value={roundTitle} placeholder="Wofür? (z. B. Essen gehen)" />
      <button type="submit" class="fill" disabled={chosenList.length === 0}>
        {chosenList.length === 0 ? "Zeiten unten wählen" : `${chosenList.length} Zeiten kopieren & merken`}
      </button>
    </form>
  {/if}

  <div class="body">
    <section class="list">
      <h3>Freie Zeiten ({openings.length})</h3>
      {#if loading && openings.length === 0}
        <p class="quiet">Suche freie Zeiten …</p>
      {:else if openings.length === 0}
        <p class="quiet">Keine passende freie Zeit in diesem Zeitraum.</p>
      {:else}
        {#each openings as o (openingKey(o))}
          {@const key = openingKey(o)}
          {@const isChosen = key in chosen}
          <div class="slot" class:chosen={isChosen}>
            <button
              class="slot-main"
              onclick={() => {
                if (asking) toggleOffer(o);
                else {
                  onselect(o.date);
                  onpick(o.date, o.allDay ? null : hhmm(o.from));
                }
              }}
            >
              <span class="slot-day">{dayAndMonth(o.date, today)}</span>
              <span class="slot-time">
                {o.allDay ? "ganztägig frei" : `${hhmm(o.from)}–${hhmm(o.until)}`}
              </span>
              {#if o.after || o.before || o.wholeDay.length || o.offered}
                <span class="slot-meta">
                  {[
                    o.after ? `nach ${o.after.title}` : null,
                    o.before ? `vor ${o.before.title}` : null,
                    ...o.wholeDay,
                    o.offered ? `angeboten: ${o.offered}` : null,
                  ]
                    .filter(Boolean)
                    .join(" · ")}
                </span>
              {/if}
            </button>
            {#if asking}
              <button class="chip" class:on={isChosen} onclick={() => toggleOffer(o)}>
                {isChosen ? "✓ Gewählt" : "+ Vorschlagen"}
              </button>
            {/if}
          </div>
        {/each}
      {/if}
    </section>

    <section class="rounds">
      <h3>Andere fragen ({rounds.length})</h3>
      {#if rounds.length === 0}
        <p class="quiet">
          Keine offenen Runden. Klicke auf „Andere fragen“, wähle freie Zeiten und kopiere sie in einen Chat.
        </p>
      {:else}
        {#each rounds as r (r.id)}
          <div class="round" class:over={r.over}>
            <div class="round-head">
              <strong>{r.title}</strong>
              <div class="round-actions">
                <button class="quiet-btn" onclick={() => copyText(shareText(r.title, r.offers))}>Text kopieren</button>
                <button class="quiet-btn" onclick={() => startAnswer(r)}>Antwort</button>
                <button class="quiet-btn danger" onclick={() => closeRound(r)}>Beenden</button>
              </div>
            </div>
            <div class="offers">
              {#each r.offers as o, idx (idx)}
                {@const isBest = r.best.includes(idx)}
                {@const who = r.answers.filter((a) => a.suits.includes(idx)).map((a) => a.name)}
                <div class="offer" class:best={isBest}>
                  <div>
                    <span>
                      {dayAndMonth(o.first, today)}{o.allDay ? " (ganztägig)" : `, ${o.from}–${o.until}`}
                    </span>
                    {#if who.length}
                      <span class="who"> · {who.join(", ")}</span>
                    {/if}
                  </div>
                  <button class="chip" onclick={() => takeOffer(r, o)}>Nehmen</button>
                </div>
              {/each}
            </div>
            {#if answeringId === r.id}
              <form class="answer-form" onsubmit={(e) => submitAnswer(r.id, e)}>
                <input bind:value={answerName} placeholder="Name" required />
                <div class="chips">
                  {#each r.offers as o, idx (idx)}
                    <button
                      type="button"
                      class="chip"
                      class:on={answerSuits.includes(idx)}
                      onclick={() => toggleSuit(idx)}
                    >
                      {dayAndMonth(o.first, today)}{o.allDay ? "" : ` ${o.from}`}
                    </button>
                  {/each}
                </div>
                <div class="round-actions">
                  <button type="submit" class="fill">Speichern</button>
                  <button type="button" class="quiet-btn" onclick={() => (answeringId = null)}>Abbrechen</button>
                </div>
              </form>
            {/if}
          </div>
        {/each}
      {/if}
    </section>
  </div>
</div>

<style>
  .free-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    overflow: hidden;
    padding: 12px 16px;
    gap: 12px;
    box-sizing: border-box;
  }
  .controls {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-bottom: 10px;
    border-bottom: 1px solid var(--sx-line);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }
  .label {
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-ink-2);
    min-width: 68px;
  }
  .chips {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .chip {
    border: 1px solid var(--sx-line);
    background: var(--sx-panel);
    color: var(--sx-ink);
    font: inherit;
    font-size: 12.5px;
    padding: 4px 10px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .chip.on {
    border-color: var(--sx-accent);
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .ask-toggle {
    margin-left: auto;
  }
  .ask-bar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .ask-bar input,
  .answer-form input {
    flex: 1;
    padding: 6px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
  }
  .fill {
    border: 0;
    padding: 6px 12px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font: inherit;
    font-size: 13px;
    font-weight: 600;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .fill:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 1.2fr 1fr;
    gap: 16px;
    overflow: hidden;
  }
  .list,
  .rounds {
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding-right: 4px;
  }
  h3 {
    margin: 0 0 4px;
    font-size: 11.5px;
    font-weight: 800;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .slot {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-panel);
  }
  .slot.chosen {
    border-color: var(--sx-accent);
    background: var(--sx-accent-soft);
  }
  .slot-main {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    border: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    text-align: left;
    cursor: pointer;
    padding: 0;
  }
  .slot-day {
    font-weight: 600;
    font-size: 13.5px;
  }
  .slot-time {
    font-size: 13px;
    color: var(--sx-accent-ink);
  }
  .slot-meta {
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .round {
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-panel);
    padding: 10px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .round.over {
    opacity: 0.65;
  }
  .round-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
  }
  .round-actions {
    display: flex;
    gap: 6px;
    align-items: center;
  }
  .quiet-btn {
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    font-size: 12px;
    padding: 3px 6px;
    border-radius: var(--sx-radius-s);
    cursor: pointer;
  }
  .quiet-btn:hover {
    background: var(--sx-raised, var(--sx-bg));
    color: var(--sx-ink);
  }
  .quiet-btn.danger:hover {
    color: var(--sx-danger);
  }
  .offers {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .offer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    padding: 4px 6px;
    border-radius: var(--sx-radius-s);
  }
  .offer.best {
    background: var(--sx-accent-soft);
  }
  .who {
    color: var(--sx-ink-2);
    font-size: 12px;
  }
  .answer-form {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-top: 6px;
    border-top: 1px solid var(--sx-line);
  }
  .quiet {
    color: var(--sx-ink-2);
    font-size: 13px;
    margin: 4px 0;
  }
  .bad {
    color: var(--sx-danger);
    font-size: 13px;
    margin: 0;
  }
</style>
