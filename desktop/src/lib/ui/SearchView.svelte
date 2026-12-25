<script lang="ts">
  // The search (app-beschreibung.md §6): events by title, place or preparation, first what comes,
  // then what was; below them the own types. ↑/↓ and Enter from the field. What the day knows is
  // found at once, the years around once they are read.
  import { onMount } from "svelte";
  import { readForSearch, search } from "../backend";
  import type { Found, Hit } from "../types";
  import { foundNothing, hitLine, hitMore } from "../words";

  interface Props {
    query: string;
    today: string;
    onevent: (hit: Hit) => void;
    ontype: (id: string) => void;
  }
  let { query = $bindable(), today, onevent, ontype }: Props = $props();

  let found = $state<Found | null>(null);
  let reading = $state(true);
  let incomplete = $state(false);
  let at = $state(0);
  let field: HTMLInputElement;
  let list = $state<HTMLElement>();
  let asked = 0;

  /** Only the answer to the last question counts. */
  async function look(typed: string): Promise<void> {
    const mine = ++asked;
    const answer = await search(typed);
    if (mine === asked) found = answer;
  }

  $effect(() => {
    at = 0;
    void look(query);
  });

  onMount(async () => {
    field.select();
    try {
      incomplete = !(await readForSearch());
    } catch {
      incomplete = true;
    }
    reading = false;
    await look(query);
  });

  const count = $derived(found ? found.coming.length + found.past.length + found.types.length : 0);

  function onkeydown(e: KeyboardEvent): void {
    if (!count) return;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      at = (at + (e.key === "ArrowDown" ? 1 : -1) + count) % count;
      list?.querySelectorAll(".hit")[at]?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter") {
      list?.querySelectorAll<HTMLElement>(".hit")[at]?.click();
    } else return;
    e.preventDefault();
  }
</script>

{#snippet hits(title: string, of: Hit[], first: number)}
  {#if of.length}
    <h2 class="zone">{title}</h2>
    {#each of as h, i (h.uid + h.date + (h.slot?.start ?? ""))}
      <button class="hit" class:at={at === first + i} onclick={() => onevent(h)}>
        <span class="title">{h.title}</span>
        <span class="line">{hitLine(h, today)}</span>
        {#if hitMore(h, today)}<span class="line">{hitMore(h, today)}</span>{/if}
      </button>
    {/each}
  {/if}
{/snippet}

<input
  class="search"
  type="search"
  placeholder="Termin, Ort, Vorbereitung oder Typ"
  aria-label="Suchen"
  bind:value={query}
  bind:this={field}
  {onkeydown}
/>
<div bind:this={list}>
  {#if found}
    {@render hits("Kommend", found.coming, 0)}
    {@render hits("Vergangen", found.past, found.coming.length)}
    {#if found.types.length}
      <h2 class="zone">Typen</h2>
      {#each found.types as t, i (t.id)}
        <button class="hit" class:at={at === found.coming.length + found.past.length + i} onclick={() => ontype(t.id)}>
          <span class="title">{t.name}</span>
          <span class="line">{t.preparations.join(", ")}</span>
        </button>
      {/each}
    {/if}
    {#if found.more}<p class="note">Es gibt noch mehr Treffer. Ein weiteres Wort hilft.</p>{/if}
    {#if !count && !reading}<p class="note">{foundNothing(found)}</p>{/if}
  {/if}
  <p class="note" role="status">
    {#if reading && query}Frühere und spätere Termine werden noch gelesen …
    {:else if incomplete}Nicht alle Termine ließen sich lesen. Es können Treffer fehlen.
    {:else if !query}Gesucht wird zwei Jahre zurück und ein Jahr voraus.{/if}
  </p>
</div>

<style>
  .search {
    width: 100%;
    box-sizing: border-box;
    padding: 8px 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
  }
  .zone {
    margin: 14px 0 4px;
    font-size: 12px;
    font-weight: 500;
    color: var(--sx-ink-3);
  }
  .hit {
    display: flex;
    flex-direction: column;
    gap: 1px;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .hit:hover {
    background: var(--sx-hover);
  }
  .hit.at {
    background: var(--sx-accent-soft);
  }
  .title {
    font-weight: 600;
  }
  .line {
    font-size: 12.5px;
    color: var(--sx-ink-2);
  }
  .note {
    margin: 10px;
    font-size: 12.5px;
    color: var(--sx-ink-3);
  }
  .note:empty {
    display: none;
  }
</style>
