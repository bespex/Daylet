<script lang="ts">
  // Shown while Daylet runs on sample data before an account is connected.
  let {
    onconnect,
    ondismiss,
  }: {
    onconnect: () => void;
    ondismiss: () => void;
  } = $props();
</script>

<article class="card">
  <div class="kicker">Vorschau</div>
  <div class="title">Das ist noch ein Beispieltag.</div>
  <p>Schau dich gern um – sobald dein Kalender verbunden ist, zeigt das Sonnenband deine echte freie Zeit.</p>
  <div class="row">
    <button type="button" onclick={ondismiss}>Später</button>
    <button type="button" class="take" onclick={onconnect}>Kalender verbinden</button>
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
  button:hover {
    background: var(--sx-hover);
  }
</style>
