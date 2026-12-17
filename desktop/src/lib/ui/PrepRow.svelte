<script lang="ts">
  // One preparation: a check box and a name, a small note behind it, and the one move that fits:
  // ↑ to take it to the viewed day, ↓ to lay a resolution back to *Voraus*.
  let {
    title,
    done,
    note = "",
    up = "",
    down = false,
    ontoggle,
    onup,
    ondown,
  }: {
    title: string;
    done: boolean;
    note?: string;
    up?: string;
    down?: boolean;
    ontoggle: () => void;
    onup?: () => void;
    ondown?: () => void;
  } = $props();
</script>

<div class="row" class:done>
  <button class="check" role="checkbox" aria-checked={done} aria-label={title} onclick={ontoggle}>
    {#if done}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12l5 5L20 7" /></svg>{/if}
  </button>
  <span class="title">{title}</span>
  {#if note}<span class="note">· {note}</span>{/if}
  <span class="grow"></span>
  {#if up && !done}
    <button class="move" title={`Für ${up} vornehmen`} onclick={onup}>↑ {up}</button>
  {/if}
  {#if down}
    <button class="move" title="Zurück nach Voraus" aria-label="Zurück nach Voraus" onclick={ondown}>↓</button>
  {/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 28px;
  }
  .check {
    flex: none;
    width: 16px;
    height: 16px;
    padding: 0;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--sx-line-strong);
    border-radius: 4px;
    background: var(--sx-field, transparent);
    cursor: pointer;
  }
  .done .check {
    background: var(--sx-accent);
    border-color: var(--sx-accent);
  }
  .check svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: var(--sx-on-accent);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .title {
    min-width: 0;
  }
  .done .title {
    color: var(--sx-ink-3);
    text-decoration: line-through;
  }
  .note {
    flex: none;
    font-size: 11.5px;
    color: var(--sx-ink-3);
  }
  .grow {
    flex: 1;
  }
  .move {
    flex: none;
    border: 0;
    background: none;
    font-size: 11.5px;
    color: var(--sx-ink-2);
    padding: 2px 6px;
    border-radius: var(--sx-radius-s);
    cursor: pointer;
    opacity: 0;
  }
  .row:hover .move,
  .move:focus-visible {
    opacity: 1;
  }
  .move:hover {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
  }
</style>
