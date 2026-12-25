<script lang="ts">
  // Asked once after an account was connected: remind on this machine, start at login? Both stay off
  // unless the user agrees.
  let { onanswer }: { onanswer: (remind: boolean, atLogin: boolean) => void } = $props();

  let remind = $state(false);
  let atLogin = $state(false);
</script>

<article class="card">
  <div class="kicker">Kurz gefragt</div>
  <div class="title">Soll Daylet dich auf diesem Rechner erinnern?</div>
  <label><input type="checkbox" bind:checked={remind} />An Termine und offene Vorbereitungen erinnern</label>
  <label><input type="checkbox" bind:checked={atLogin} />Beim Anmelden starten</label>
  <p>
    Daylet erinnert nur, solange es läuft. Erinnert deine bisherige Kalender-App weiter, kommt alles doppelt. Ändern
    kannst du beides unter Einstellungen.
  </p>
  <div class="row">
    <button onclick={() => onanswer(false, false)}>Nichts davon</button>
    <button class="take" disabled={!remind && !atLogin} onclick={() => onanswer(remind, atLogin)}>Übernehmen</button>
  </div>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    background: var(--sx-raised);
  }
  .kicker {
    font-size: 11px;
    font-weight: 700;
    color: var(--sx-ink-2);
  }
  .title {
    font-weight: 600;
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 28px;
    cursor: pointer;
  }
  input {
    accent-color: var(--sx-accent);
  }
  p {
    margin: 0;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 4px;
  }
  button {
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    cursor: pointer;
  }
  .take {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .take:disabled {
    color: var(--sx-ink-3);
    cursor: default;
  }
  button:hover:not(:disabled) {
    background: var(--sx-hover);
  }
</style>
