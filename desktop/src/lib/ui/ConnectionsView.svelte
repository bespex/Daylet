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
    getCalendars,
    onEventsChanged,
    readAgain,
  } from "../backend";
  import type { Calendars, Connection, Problem } from "../types";
  import { argb, connectionState, problem as problemText } from "../words";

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

  const connected = $derived(!!connection?.address);
  const form = $derived(!!connection && (!connected || changing));
  $effect(() => {
    editing = form && (busy || !!(address || user || password));
  });

  async function load(): Promise<void> {
    calendars = await getCalendars();
  }

  function change(): void {
    address = connection?.address ?? "";
    user = connection?.user ?? "";
    password = "";
    failed = "";
    leaving = false;
    changing = true;
  }

  function clear(): void {
    address = user = password = failed = "";
    changing = false;
  }

  async function submit(e: SubmitEvent): Promise<void> {
    e.preventDefault();
    if (busy) return;
    busy = true;
    failed = "";
    try {
      await connect(address, user, password);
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
    await chooseCalendar(address, chosen);
    await load();
  }

  async function birthdays(shown: boolean): Promise<void> {
    await chooseBirthdays(shown);
    await load();
  }

  onMount(() => {
    void load();
    void onEventsChanged(() => void load());
  });
</script>

<section>
  <h2 class="zone"><span>Konto</span><span class="scope">nur hier</span></h2>

  {#if connection && connected && !changing}
    <div class="account">
      <div class="name">{connection.user}</div>
      <div class="quiet">{connection.address}</div>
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
        Anbieter oder Adresse
        <input
          bind:value={address}
          placeholder="mailbox.org oder https://…"
          autocomplete="off"
          spellcheck="false"
          disabled={busy}
          required
        />
      </label>
      <label>
        Benutzername
        <input
          bind:value={user}
          placeholder="oft die E-Mail-Adresse"
          autocomplete="off"
          spellcheck="false"
          disabled={busy}
          required
        />
      </label>
      <label>
        Passwort
        <input type="password" bind:value={password} autocomplete="off" disabled={busy} required />
      </label>
      <p class="quiet">
        Viele Anbieter verlangen hier ein eigenes Anwendungspasswort. Es liegt im Schlüsselbund deines Systems. Daylet
        liest nur und ändert auf dem Server nichts.
      </p>
      {#if failed}<p class="state bad" role="alert">{failed}</p>{/if}
      <div class="buttons">
        {#if changing}<button type="button" class="plain" disabled={busy} onclick={clear}>Abbrechen</button>{/if}
        <button type="submit" class="fill" disabled={busy}>{busy ? "Verbindet …" : "Verbinden"}</button>
      </div>
    </form>
  {/if}
</section>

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
  form input {
    padding: 8px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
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
