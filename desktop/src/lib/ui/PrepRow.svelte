<script lang="ts">
  // One preparation, as on the phone: a check box in the column of the times, the name, below it a
  // small note; then the one move that fits: ↑ to take it to the viewed day, ↓ to lay a resolution back
  // to *Voraus*. The move shows on hover; the right mouse button opens the menu of the row.
  let {
    title,
    done,
    note = "",
    noteAccent = false,
    up = "",
    down = false,
    box = 34,
    ontoggle,
    onup,
    ondown,
    onmenu,
    onopen,
    plain = false,
  }: {
    title: string;
    done: boolean;
    note?: string;
    noteAccent?: boolean;
    up?: string;
    down?: boolean;
    /** Width of the column of the box, in px. */
    box?: number;
    ontoggle: () => void;
    onup?: () => void;
    ondown?: () => void;
    onmenu?: (e: MouseEvent) => void;
    /** Show the preparation. */
    onopen?: () => void;
    /** Done is only the tick: the name is not struck out. */
    plain?: boolean;
  } = $props();
</script>

<div
  class="row"
  class:done
  class:plain
  role="group"
  aria-label={title}
  oncontextmenu={(e) => {
    if (!onmenu) return;
    e.preventDefault();
    onmenu(e);
  }}
>
  <span class="box" style:width={`${box}px`}>
    <button class="check" role="checkbox" aria-checked={done} aria-label={title} onclick={ontoggle}>
      {#if done}<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12l5 5L20 7" /></svg>{/if}
    </button>
  </span>
  <!-- a click on the name shows the preparation, it does not tick it (benutzerfuehrung.md §2) -->
  <svelte:element
    this={onopen ? "button" : "span"}
    class="text"
    role={onopen ? "button" : undefined}
    title={onopen ? "Vorbereitung ansehen" : undefined}
    onclick={onopen}
  >
    <span class="title">{title}</span>
    {#if note}<span class="note" class:accent={noteAccent}>{note}</span>{/if}
  </svelte:element>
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
    min-height: 34px;
    border-radius: var(--sx-radius-m);
  }
  .row:hover {
    background: color-mix(in srgb, var(--sx-hover) 60%, transparent);
  }
  .box {
    flex: none;
    display: flex;
    align-items: center;
  }
  .check {
    width: 17px;
    height: 17px;
    padding: 0;
    display: grid;
    place-items: center;
    border: 1.5px solid var(--sx-line-strong);
    border-radius: 4px;
    background: var(--sx-field, transparent);
    cursor: pointer;
  }
  .check:hover {
    border-color: var(--sx-accent);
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
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    padding: 4px 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
  }
  button.text {
    cursor: pointer;
  }
  .title {
    font-size: 14px;
  }
  .done:not(.plain) .title {
    color: var(--sx-ink-3);
    text-decoration: line-through;
  }
  .note {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .note.accent {
    color: var(--sx-accent-ink);
  }
  .move {
    flex: none;
    border: 0;
    background: none;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--sx-accent-ink);
    padding: 4px 8px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    opacity: 0;
  }
  .row:hover .move,
  .move:focus-visible {
    opacity: 1;
  }
  .move:hover {
    background: var(--sx-accent-soft);
  }
</style>
