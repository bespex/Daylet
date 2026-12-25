<script lang="ts">
  // Verbindungen (app-beschreibung.md §8): the CalDAV/CardDAV account with its state, the form to set
  // it up or change it, and the calendars that count. What is typed stays while the popover is hidden
  // (fetching a password takes the focus away): `editing` tells the app not to leave this page.
  import { onMount } from "svelte";
  import {
    chooseBirthdays,
    chooseCalendar,
    connect,
    disconnect,
    findProvider,
    getCalendars,
    pauseCalendar,
    getProviders,
    openProviderLink,
    onEventsChanged,
    readAgain,
  } from "../backend";
  import type { Calendars, Connection, Problem, Provider } from "../types";
  import PairPhone from "./PairPhone.svelte";
  import { argb, connectionState, problem as problemText, syncState } from "../words";

  let {
    connection,
    editing = $bindable(false),
    onchange,
  }: { connection: Connection | null; editing?: boolean; onchange: () => Promise<void> } = $props();

  let calendars = $state<Calendars | null>(null);
  let address = $state("");
  let user = $state("");
  let password = $state("");
  let changing = $state(false);
  let leaving = $state(false);
  let busy = $state(false);
  let failed = $state("");
  let choice = $state("");
  /** The known services; the one picked in the list (null: from the address, "": another one, the
   * server is typed), and the provider in use with the login name for the typed address. */
  let offers = $state<Provider[]>([]);
  let picked = $state<string | null>(null);
  let found = $state<Provider | null>(null);
  const provider = $derived(picked === "" ? null : found);
  /** Without a provider the server and the user name are typed. */
  const manual = $derived(!provider);

  // what is typed is searched in the list as it changes
  let asked = 0;
  $effect(() => {
    const typed = address;
    const id = picked || null;
    const n = ++asked;
    void findProvider(typed, id).then((p) => {
      if (n === asked) found = p;
    });
  });

  const connected = $derived(!!connection?.address);
  const form = $derived(!!connection && (!connected || changing));
  $effect(() => {
    editing = form && (busy || !!(address || user || password));
  });

  async function load(): Promise<void> {
    calendars = await getCalendars();
  }

  function pick(e: Event): void {
    const v = (e.currentTarget as HTMLSelectElement).value;
    picked = v === "auto" ? null : v;
  }

  function change(): void {
    // with a provider the e-mail address is what is typed, the server comes from the list
    const mail = connection?.provider && connection.user?.includes("@");
    address = (mail ? connection?.user : connection?.address) ?? "";
    user = connection?.user ?? "";
    picked = null;
    password = "";
    failed = "";
    leaving = false;
    changing = true;
  }

  function clear(): void {
    address = user = password = failed = "";
    picked = null;
    changing = false;
  }

  async function submit(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (busy) return;
    busy = true;
    failed = "";
    try {
      await connect(address, manual ? user : "", password, provider?.id ?? null);
      await onchange();
      clear();
      await load();
    } catch (p) {
      failed = problemText(p as Problem);
    } finally {
      busy = false;
    }
  }

  async function leave(): Promise<void> {
    failed = "";
    try {
      await disconnect();
      leaving = false;
      await onchange();
    } catch (p) {
      failed = problemText(p as Problem);
    }
    await load();
  }

  async function choose(address: string, chosen: boolean): Promise<void> {
    choice = "";
    if (!chosen && calendars?.calendars.filter((c) => c.chosen).length === 1) {
      choice = "Ein Kalender muss zählen.";
      return;
    }
    try {
      await chooseCalendar(address, chosen);
    } catch (e) {
      choice = String(e);
    }
    await load();
  }

  async function pause(address: string, paused: boolean): Promise<void> {
    choice = "";
    try {
      await pauseCalendar(address, paused);
    } catch (e) {
      choice = String(e);
    }
    await load();
  }

  async function birthdays(shown: boolean): Promise<void> {
    choice = "";
    try {
      await chooseBirthdays(shown);
    } catch (e) {
      choice = String(e);
    }
    await load();
  }

  onMount(() => {
    void load();
    void getProviders().then((all) => (offers = all));
    void onEventsChanged(() => void load());
  });
</script>

<section>
  <h2 class="zone"><span>Konto</span><span class="scope">nur hier</span></h2>

  {#if connection && connected && !changing}
    <div class="account">
      <div class="name">{connection.user}</div>
      <div class="quiet">{connection.provider ? `${connection.provider} · ` : ""}{connection.address}</div>
      <p class="state" class:bad={!!connection.problem} role="status">{connectionState(connection)}</p>
      {#if failed}<p class="state bad" role="alert">{failed}</p>{/if}
      {#if connection.fixed}
        <p class="quiet">Vorgegeben beim Start (DAYLET_DAV_ADDRESS), hier nicht änderbar.</p>
      {:else if leaving}
        <p>Daylet vergisst Adresse und Passwort. Deine Vorbereitungen und Typen bleiben.</p>
        <div class="buttons">
          <button class="plain" onclick={() => (leaving = false)}>Abbrechen</button>
          <button class="fill" onclick={leave}>Trennen</button>
        </div>
      {:else}
        <div class="buttons">
          <button class="plain" disabled={connection.reading} onclick={() => readAgain()}>Jetzt laden</button>
          <button class="plain" onclick={change}>Zugang ändern</button>
          <button class="plain" onclick={() => (leaving = true)}>Trennen …</button>
        </div>
      {/if}
    </div>
  {:else if form}
    {#if !connected}
      <p>Verbinde deinen Kalender und dein Adressbuch über CalDAV und CardDAV. Bis dahin siehst du Beispieldaten.</p>
    {/if}
    <form onsubmit={submit}>
      <label>
        Anbieter
        <select value={picked ?? "auto"} onchange={pick} disabled={busy}>
          <option value="auto">
            {picked === null && found ? `${found.name} (erkannt)` : "Aus der E-Mail-Adresse erkennen"}
          </option>
          {#each offers as p (p.id)}
            <option value={p.id}>{p.name}</option>
          {/each}
          <option value="">Anderer Anbieter – Server angeben</option>
        </select>
      </label>
      {#if picked === ""}
        <label>
          Adresse des CalDAV-Servers
          <input
            bind:value={address}
            placeholder="https://dav.example.org/ oder example.org"
            autocomplete="off"
            spellcheck="false"
            disabled={busy}
            required
          />
        </label>
      {:else}
        <label>
          E-Mail-Adresse
          <input
            bind:value={address}
            placeholder={provider ? `name@${provider.domain}` : "name@mailbox.org"}
            autocomplete="off"
            spellcheck="false"
            disabled={busy}
            required
          />
        </label>
      {/if}
      {#if provider}
        <div class="hint">
          {#if provider.note}<p>{provider.note}</p>{/if}
          {#if !provider.note && !provider.appPassword}<p>Melde dich mit deinem gewohnten Passwort an.</p>{/if}
          {#if provider.user}<p class="login">Anmeldename: {provider.user}</p>{/if}
          {#if provider.appPasswordLink || provider.docsLink}
            <div class="links">
              {#if provider.appPasswordLink}
                <button type="button" class="link" onclick={() => openProviderLink(provider.id, "appPassword")}>
                  Anleitung zum Anwendungspasswort ↗
                </button>
              {/if}
              {#if provider.docsLink}
                <button type="button" class="link" onclick={() => openProviderLink(provider.id, "docs")}>
                  Hilfe des Anbieters ↗
                </button>
              {/if}
            </div>
          {/if}
        </div>
      {:else if picked === null && address.includes("@")}
        <p class="quiet">
          Diesen Anbieter kennt Daylet nicht. Es sucht den Server selbst. Klappt das nicht, wähle oben „Anderer
          Anbieter“ und gib die Adresse des Servers an.
        </p>
      {/if}
      {#if manual}
        <label>
          Benutzername
          <input
            bind:value={user}
            placeholder={picked === "" ? "oft die E-Mail-Adresse" : "leer: die E-Mail-Adresse"}
            autocomplete="off"
            spellcheck="false"
            disabled={busy}
            required={picked === ""}
          />
        </label>
      {/if}
      <label>
        {provider?.appPassword ? "Anwendungspasswort" : "Passwort"}
        <input type="password" bind:value={password} autocomplete="off" disabled={busy} required />
      </label>
      <p class="quiet">
        Das Passwort liegt im Schlüsselbund deines Systems. Daylet liest Termine und Kontakte und schreibt nur, was du
        an einem Termin änderst. Für seine eigenen Daten legt es in deinem Konto zwei Aufgabenlisten an, „Daylet“ und
        „Daylet · Typen“.
      </p>
      {#if failed}<p class="state bad" role="alert">{failed}</p>{/if}
      <div class="buttons">
        {#if changing}<button type="button" class="plain" disabled={busy} onclick={clear}>Abbrechen</button>{/if}
        <button type="submit" class="fill" disabled={busy}>{busy ? "Verbindet …" : "Verbinden"}</button>
      </div>
    </form>
  {/if}
</section>

{#if connection && connected && !changing}
  <section>
    <h2 class="zone"><span>Abgleich</span><span class="scope shared">alle Geräte</span></h2>
    <p class="state" class:bad={!!connection.sync.problem} role="status">{syncState(connection.sync)}</p>
    <p class="quiet">
      Vorbereitungen, Typen, deine Antworten zu „frei“ und „weg“ und die gemeinsamen Einstellungen liegen in deinem
      Konto in den Aufgabenlisten „Daylet“ und „Daylet · Typen“.
    </p>
  </section>
  <PairPhone />
{/if}

{#if connected && calendars && calendars.source === "server"}
  <section>
    <h2 class="zone"><span>Kalender, die zählen</span><span class="scope shared">alle Geräte</span></h2>
    {#each calendars.calendars as c (c.address)}
      <label class="choice">
        <input
          type="checkbox"
          checked={c.chosen}
          onchange={(e) => {
            const box = e.currentTarget;
            void choose(c.address, box.checked).then(() => {
              box.checked = calendars?.calendars.find((x) => x.address === c.address)?.chosen ?? false;
            });
          }}
        />
        <i style:background={argb(c.color) ?? "var(--sx-ink-3)"}></i>
        <span>{c.name}</span>
      </label>
    {:else}
      <p class="quiet">{connection?.readAt ? "Keine Kalender gefunden." : "Erscheint, sobald Daylet geladen hat."}</p>
    {/each}
    {#if choice}<p class="state bad" role="alert">{choice}</p>{/if}
    {#if calendars.birthdays > 0}
      <label class="choice">
        <input type="checkbox" checked={calendars.showBirthdays} onchange={(e) => birthdays(e.currentTarget.checked)} />
        <i class="none"></i>
        <span>Geburtstage aus Kontakten <span class="quiet">{calendars.birthdays}</span></span>
      </label>
    {/if}
  </section>
  {#if calendars.calendars.length}
    <section>
      <h2 class="zone"><span>Pausieren, wenn ich frei habe</span><span class="scope shared">alle Geräte</span></h2>
      <p class="quiet">
        Termine mit Uhrzeit aus diesen Kalendern nehmen dann keine Sonne und erinnern nicht. Sie bleiben blass stehen.
      </p>
      {#each calendars.calendars.filter((c) => c.chosen) as c (c.address)}
        <label class="choice">
          <input type="checkbox" checked={c.paused} onchange={(e) => void pause(c.address, e.currentTarget.checked)} />
          <i style:background={argb(c.color) ?? "var(--sx-ink-3)"}></i>
          <span>{c.name}</span>
        </label>
      {/each}
    </section>
  {/if}
{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
  }
  .zone {
    display: flex;
    justify-content: space-between;
    margin: 0 0 8px;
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
  p {
    margin: 0 0 12px;
    line-height: 1.5;
  }
  .name {
    font-weight: 600;
  }
  .quiet {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .state {
    margin: 8px 0 12px;
    color: var(--sx-ink-2);
  }
  .state.bad {
    color: var(--sx-danger);
  }
  form {
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 400px;
  }
  form p {
    margin: 0;
  }
  form label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  form input,
  form select {
    padding: 8px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
  }
  .hint {
    padding: 10px 12px;
    border-radius: var(--sx-radius-m);
    background: var(--sx-accent-soft);
    color: var(--sx-ink);
    font-size: 12px;
  }
  .hint p {
    margin: 0 0 6px;
  }
  .hint p:last-child {
    margin: 0;
  }
  .login {
    color: var(--sx-ink-2);
  }
  .links {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 14px;
  }
  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--sx-accent-ink);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
  }
  .buttons {
    display: flex;
    gap: 8px;
  }
  .buttons button {
    padding: 7px 14px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font-weight: 600;
  }
  .buttons button:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .plain {
    border: 1px solid var(--sx-line);
    background: var(--sx-raised);
  }
  .plain:hover:not(:disabled) {
    background: var(--sx-hover);
  }
  .fill {
    border: 1px solid transparent;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .choice {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 32px;
    cursor: pointer;
  }
  .choice input {
    margin: 0;
    width: 15px;
    height: 15px;
    accent-color: var(--sx-accent-fill, var(--sx-accent));
  }
  .choice i {
    width: 9px;
    height: 9px;
    border-radius: 50%;
  }
  .choice i.none {
    background: none;
  }
</style>
