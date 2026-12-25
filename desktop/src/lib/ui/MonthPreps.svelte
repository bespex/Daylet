<script lang="ts">
  // Zoom level M, above the week list (ZoomViews.kt, MonthWeekList): what is to be prepared for the
  // chosen week.
  import type { Day } from "../types";
  import { dayAndMonth } from "../words";
  import PrepRow from "./PrepRow.svelte";

  let { day, ontoggle, onprep }: { day: Day; ontoggle: (id: string) => void; onprep: (id: string) => void } = $props();

  const items = $derived.by(() => {
    const [first, last] = [day.week[0].date, day.week[6].date];
    const list = day.due.map((d) => ({
      id: d.id,
      title: d.title,
      done: d.done,
      note: `${d.event} · ${dayAndMonth(d.eventDate, day.today)}`,
    }));
    for (const g of day.ahead) {
      if (g.date < first || g.date > last) continue;
      for (const p of g.preparations) {
        if (!list.some((x) => x.id === p.id))
          list.push({
            id: p.id,
            title: p.title,
            done: p.done,
            note: `${g.title} · ${dayAndMonth(g.date, day.today)}`,
          });
      }
    }
    return list;
  });
  const open = $derived(items.filter((i) => !i.done).length);
</script>

{#if items.length}
  <section class="preps">
    <header>
      <strong>Vorbereitungen · KW {day.weekNumber}</strong>
      <span>{open ? `${open} offen` : "alles erledigt"}</span>
    </header>
    {#each items as p (p.id)}
      <PrepRow
        title={p.title}
        done={p.done}
        note={p.note}
        box={30}
        ontoggle={() => ontoggle(p.id)}
        onopen={() => onprep(p.id)}
      />
    {/each}
  </section>
{/if}

<style>
  .preps {
    margin: 10px 14px 0;
    padding: 8px 12px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    background: var(--sx-raised);
  }
  header {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  header span {
    color: var(--sx-ink-3);
  }
</style>
