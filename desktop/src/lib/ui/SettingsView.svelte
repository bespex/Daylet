<script lang="ts">
  // *Einstellungen* (benachrichtigungen.md §3, app-beschreibung.md §8), as the phone's pages
  // *Benachrichtigungen* and *Darstellung* on one page, since the desktop has the room: reminders on
  // this machine, the general times for all devices, the start at login, how the day is drawn.
  import { onDestroy, onMount } from "svelte";
  import {
    getAutostart,
    getDiagnosticsInfo,
    getDiagnosticsReport,
    getNotifySettings,
    getToggleKey,
    getWindowForm,
    notifyHere,
    notifyTest,
    openDataDir,
    openIssueTracker,
    setAutostart,
    setNotifySettings,
    setToggleKey,
    setWindowForm,
    suspendToggleKey,
    type DiagnosticsInfo,
  } from "../backend";
  import { friendlyError } from "../errors";
  import { comboFromEvent, keyLabel } from "../keys";
  import type { DayRule, NotifySettings, ToggleKey, WindowForm } from "../types";
  import { before, noticeDay } from "../words";
  import TimeField from "./TimeField.svelte";

  /** The steps before an appointment, in minutes; null is none. */
  const STEPS: (number | null)[] = [null, 0, 5, 10, 15, 30, 60, 120, 1440];

  let notify = $state<NotifySettings | null>(null);
  let autostart = $state(false);
  let problem = $state("");
  let tested = $state(false);
  let toggle = $state<ToggleKey | null>(null);
  let shape = $state<WindowForm | null>(null);
  let diagInfo = $state<DiagnosticsInfo | null>(null);
  let diagCopied = $state(false);

  onMount(async () => {
    try {
      [notify, autostart, toggle, shape, diagInfo] = await Promise.all([
        getNotifySettings(),
        getAutostart(),
        getToggleKey(),
        getWindowForm(),
        getDiagnosticsInfo(),
      ]);
    } catch (e) {
      problem = friendlyError(e);
    }
  });

  async function copyDiagnostics(): Promise<void> {
    problem = "";
    try {
      const report = await getDiagnosticsReport();
      await navigator.clipboard.writeText(report);
      diagCopied = true;
      setTimeout(() => (diagCopied = false), 2000);
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  async function attempt(work: () => Promise<void>): Promise<void> {
    problem = "";
    try {
      await work();
      notify = await getNotifySettings();
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  function here(on: boolean): Promise<void> {
    return attempt(() => notifyHere(on));
  }

  function change(next: NotifySettings): Promise<void> {
    notify = next;
    return attempt(() => setNotifySettings(next));
  }

  /** Changing the day brings its usual time. */
  function ruleOn(rule: DayRule, on: DayRule["on"]): DayRule {
    if (on === rule.on) return rule;
    return { on, at: on === "eve" ? "18:00" : on === "day" ? "09:00" : rule.at };
  }

  async function start(on: boolean): Promise<void> {
    problem = "";
    try {
      await setAutostart(on);
      autostart = on;
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  // The key that shows or hides the popover (as in Tasqlet): click the field, press the combination;
  // Esc cancels, Backspace clears.
  let recording = $state(false);
  let keyProblem = $state("");
  const problems = (code: string): string =>
    code === "taken"
      ? "Diese Taste ist schon belegt, von einem anderen Programm oder dem Desktop. Die bisherige bleibt."
      : code === "invalid"
        ? "Diese Taste geht nicht."
        : code === "unsupported"
          ? "Unter Wayland dürfen Programme keine globalen Tasten belegen."
          : code;

  async function record(on: boolean): Promise<void> {
    if (recording === on) return;
    recording = on;
    await suspendToggleKey(on);
  }

  function onRecordKey(e: KeyboardEvent): void {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    const plain = !e.ctrlKey && !e.altKey && !e.metaKey && !e.shiftKey;
    if (plain && e.key === "Escape") return void record(false);
    if (plain && (e.key === "Backspace" || e.key === "Delete")) return void keepKey("");
    const combo = comboFromEvent(e);
    if (combo) void keepKey(combo);
  }

  async function keepKey(combo: string): Promise<void> {
    keyProblem = "";
    try {
      await setToggleKey(combo);
    } catch (e) {
      keyProblem = problems(String(e));
    }
    await record(false);
    toggle = await getToggleKey();
  }

  onDestroy(() => {
    if (recording) void suspendToggleKey(false);
  });

  async function reshape(next: WindowForm): Promise<void> {
    problem = "";
    try {
      await setWindowForm(next);
      shape = next;
    } catch (e) {
      problem = friendlyError(e);
    }
  }

  async function test(): Promise<void> {
    await attempt(notifyTest);
    tested = true;
  }
</script>

{#snippet dayRule(label: string, rule: DayRule, set: (r: DayRule) => void)}
  <div class="row">
    <span class="label">{label}</span>
    <select
      value={rule.on}
      aria-label={label}
      onchange={(e) => set(ruleOn(rule, (e.target as HTMLSelectElement).value as DayRule["on"]))}
    >
      {#each ["eve", "day", "never"] as on (on)}<option value={on}>{noticeDay(on)}</option>{/each}
    </select>
    {#if rule.on !== "never"}
      <TimeField value={rule.at} label={`${label}, Uhrzeit`} onpick={(at) => set({ ...rule, at })} />
    {/if}
  </div>
{/snippet}

<section class="page">
  <h2 class="zone"><span>Dieser Rechner</span><span class="scope">nur hier</span></h2>
  {#if notify}
    <label class="row switch-row">
      <span class="label">Auf diesem Rechner erinnern</span>
      <input type="checkbox" class="switch" checked={notify.enabled} onchange={(e) => here(e.currentTarget.checked)} />
    </label>
    {#if notify.enabled}
      <div class="row">
        <span class="label">Testmeldung</span>
        <button class="plain" onclick={test}>{tested ? "Noch einmal senden" : "Senden"}</button>
      </div>
      <p class="quiet">
        Daylet meldet, solange es im Tray läuft; nach dem Aufwachen holt es nach, was noch nicht vorbei ist. Erinnert
        deine bisherige Kalender-App weiter, kommt alles doppelt. Schalte es dort ab.
      </p>
    {:else}
      <p class="quiet">Aus, bis du es einschaltest. Das Handy erinnert unabhängig davon.</p>
    {/if}
  {/if}
  <label class="row switch-row">
    <span class="label">Beim Anmelden starten</span>
    <input type="checkbox" class="switch" checked={autostart} onchange={(e) => start(e.currentTarget.checked)} />
  </label>
  {#if toggle}
    <div class="row">
      <span class="label">Taste zum Zeigen und Verstecken</span>
      {#if toggle.wayland}
        <span class="value">nicht unter Wayland</span>
      {:else}
        <button
          class="plain record"
          class:on={recording}
          onclick={() => void record(!recording)}
          onkeydown={onRecordKey}
          onblur={() => void record(false)}
        >
          {recording ? "Tasten drücken …" : toggle.keys ? keyLabel(toggle.keys) : "Keine"}
        </button>
        {#if toggle.keys && !recording}
          <button class="plain" title="Entfernen" aria-label="Taste entfernen" onclick={() => void keepKey("")}>
            ×
          </button>
        {/if}
      {/if}
    </div>
    {#if toggle.wayland}
      <p class="quiet">Lege in den Tastatur-Einstellungen deines Desktops „daylet --toggle“ auf eine Taste.</p>
    {:else if recording}
      <p class="quiet">Esc bricht ab, Rücktaste entfernt die Taste.</p>
    {:else if keyProblem}
      <p class="quiet warn" role="alert">{keyProblem}</p>
    {:else if toggle.problem}
      <p class="quiet warn">{problems(toggle.problem)}</p>
    {:else}
      <p class="quiet">Wirkt überall, auch wenn Daylet versteckt ist. Ohne Taste geht auch „daylet --toggle“.</p>
    {/if}
  {/if}
  {#if shape}
    {@const s = shape}
    <div class="row">
      <span class="label">Öffnen als</span>
      <select
        value={s.form}
        aria-label="Öffnen als"
        onchange={(e) => reshape({ ...s, form: (e.target as HTMLSelectElement).value as WindowForm["form"] })}
      >
        <option value="popover">Popover</option>
        <option value="sidebar">Seitenleiste</option>
      </select>
      {#if s.form === "sidebar"}
        <select
          value={s.side}
          aria-label="Seite"
          onchange={(e) => reshape({ ...s, side: (e.target as HTMLSelectElement).value as WindowForm["side"] })}
        >
          <option value="auto">Seite des Symbols</option>
          <option value="left">links</option>
          <option value="right">rechts</option>
        </select>
      {/if}
    </div>
    <p class="quiet">
      {s.form === "sidebar"
        ? "Die Seitenleiste nimmt die ganze Höhe des Bildschirms ein und geht hinter andere Fenster, wenn du woanders klickst, außer sie ist angeheftet."
        : "Das Popover sitzt am Tray-Symbol und verschwindet, wenn du woanders klickst, außer es ist angeheftet."}
      Das gilt für Symbol und Taste.
    </p>
  {/if}
  <div class="row">
    <span class="label">Hell oder dunkel</span>
    <span class="value">wie das System</span>
  </div>
</section>

{#if notify?.enabled}
  {@const n = notify}
  <section class="page">
    <h2 class="zone"><span>Erinnerungen</span><span class="scope shared">alle Geräte</span></h2>
    <div class="row">
      <span class="label">Termine mit Uhrzeit</span>
      <select
        aria-label="Termine mit Uhrzeit"
        value={n.timed === null ? "" : String(n.timed)}
        onchange={(e) => {
          const v = (e.target as HTMLSelectElement).value;
          void change({ ...n, timed: v === "" ? null : Number(v) });
        }}
      >
        {#each STEPS as m (m)}<option value={m === null ? "" : String(m)}>{before(m)}</option>{/each}
      </select>
    </div>
    {@render dayRule("Ganztägige Termine", n.allDay, (allDay) => change({ ...n, allDay }))}
    {@render dayRule("Geburtstage", n.birthday, (birthday) => change({ ...n, birthday }))}
    <p class="quiet">Steht am Termin selbst eine Erinnerung, gilt diese.</p>
    <div class="row">
      <label class="label" for="open-evening">Abends, was heute noch offen ist</label>
      {#if n.open.on}
        <TimeField
          value={n.open.at}
          label="Offene Vorbereitungen, Uhrzeit"
          onpick={(at) => change({ ...n, open: { ...n.open, at } })}
        />
      {/if}
      <input
        id="open-evening"
        type="checkbox"
        class="switch"
        checked={n.open.on}
        onchange={(e) => change({ ...n, open: { ...n.open, on: e.currentTarget.checked } })}
      />
    </div>
  </section>
{/if}

<section class="page">
  <h2 class="zone"><span>Anzeige</span><span class="scope shared">alle Geräte</span></h2>
  <p>Sonne zählt von 7 bis 22 Uhr.</p>
</section>

<section class="page">
  <h2 class="zone">
    <span>Über &amp; Diagnose</span>
    {#if diagInfo}<span class="scope">{diagInfo.version} · {diagInfo.package}</span>{/if}
  </h2>
  {#if diagInfo?.data_dir}
    <p class="quiet">Datenordner: <code>{diagInfo.data_dir}</code></p>
  {/if}
  <div class="row">
    <button class="plain" onclick={copyDiagnostics}>{diagCopied ? "✓ Kopiert" : "Diagnose kopieren"}</button>
    <button class="plain" onclick={() => void openDataDir()}>Datenordner öffnen</button>
    <button class="plain" onclick={() => void openIssueTracker()}>Problem melden</button>
  </div>
  <p class="quiet">
    Der Diagnose-Block enthält Version, Systeminfos und aktuelle Fehler – keine Passwörter, Termine oder Kontakte.
  </p>
</section>

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
  }
  .zone {
    display: flex;
    justify-content: space-between;
    margin: 0 0 6px;
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .scope {
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0;
    text-transform: none;
    padding: 1px 7px;
    border-radius: 999px;
    color: var(--sx-ink-3);
    border: 1px solid var(--sx-line);
  }
  .scope.shared {
    color: var(--sx-accent-ink);
    background: var(--sx-accent-soft);
    border-color: transparent;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    border-bottom: 1px solid var(--sx-line);
  }
  .label {
    flex: 1;
  }
  .value {
    color: var(--sx-ink-2);
  }
  .switch-row {
    cursor: pointer;
  }
  select {
    padding: 5px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
  }
  .plain {
    padding: 5px 12px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-raised);
    color: var(--sx-ink);
    font: inherit;
    cursor: pointer;
  }
  .plain:hover {
    background: var(--sx-hover);
  }
  p {
    margin: 8px 0 0;
    line-height: 1.5;
  }
  .quiet {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .problem {
    color: var(--sx-danger);
  }
  .record {
    min-width: 120px;
  }
  .record.on {
    border-color: var(--sx-accent);
    color: var(--sx-accent-ink);
    background: var(--sx-accent-soft);
  }
  .warn {
    color: var(--sx-danger);
  }
  .switch {
    appearance: none;
    position: relative;
    width: 40px;
    height: 22px;
    margin: 0;
    border-radius: 999px;
    background: var(--sx-line);
    cursor: pointer;
  }
  .switch::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--sx-line-strong);
    transition: left 0.15s;
  }
  .switch:checked {
    background: var(--sx-accent);
  }
  .switch:checked::after {
    left: 21px;
    background: var(--sx-on-accent, var(--sx-bg));
  }
</style>
