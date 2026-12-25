<script lang="ts">
  // Typen & Katalog (app-beschreibung.md §5, §8): own types with their cues and preparations as
  // small marks, each with its lead (a click moves it on) and × to remove; a field to add one. Below
  // the catalog with Übernehmen.
  import { onMount, tick } from "svelte";
  import { editType, getTypes, undoType } from "../backend";
  import type { Desk } from "../desk.svelte";
  import type { EventType, TypeEdit, Types } from "../types";
  import { leadLabel } from "../words";

  interface Props {
    /** A type the search found: brought in view. */
    sought?: string | null;
    desk?: Desk;
    onchange?: () => void;
  }
  let { sought = null, desk, onchange }: Props = $props();

  let types = $state<Types | null>(null);
  let drafts = $state<Record<string, string>>({});
  let editingId = $state<string | null>(null);
  let editName = $state("");
  let editCues = $state("");
  let failed = $state("");

  async function load(): Promise<void> {
    try {
      types = await getTypes();
    } catch (e) {
      failed = String(e);
    }
  }

  async function edit(e: TypeEdit, undoText?: string): Promise<void> {
    failed = "";
    try {
      await editType(e);
      await load();
      onchange?.();
      if (undoText && desk) {
        desk.show(undoText, async () => {
          desk.toast = null;
          try {
            await undoType();
            await load();
            onchange?.();
          } catch (err) {
            failed = String(err);
          }
        });
      }
    } catch (err) {
      failed = String(err);
    }
  }

  function startEdit(t: EventType): void {
    editingId = t.id;
    editName = t.name;
    editCues = t.cues.join(", ");
  }

  async function saveEdit(id: string, ev: SubmitEvent): Promise<void> {
    ev.preventDefault();
    const name = editName.trim();
    if (!name) {
      failed = "Name darf nicht leer sein.";
      return;
    }
    const cues = editCues
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean);
    editingId = null;
    await edit({ kind: "update", id, name, cues }, `Typ „${name}“ geändert.`);
  }

  async function removeType(t: EventType): Promise<void> {
    if (editingId === t.id) editingId = null;
    await edit({ kind: "delete", id: t.id }, `Typ „${t.name}“ gelöscht.`);
  }

  async function add(id: string, ev: SubmitEvent): Promise<void> {
    ev.preventDefault();
    const title = (drafts[id] ?? "").trim();
    if (!title) return;
    drafts[id] = "";
    await edit({ kind: "add", id, title });
  }

  onMount(async () => {
    await load();
    await tick();
    if (sought) document.querySelector(".type.sought")?.scrollIntoView({ block: "center" });
  });
</script>

{#if failed}
  <p class="bad" role="alert">{failed}</p>
{/if}

{#if types}
  <section>
    <h2 class="zone"><span>Deine Typen</span><span class="meta">{types.own.length}</span></h2>
    {#each types.own as t (t.id)}
      <div class="type" class:sought={t.id === sought}>
        {#if editingId === t.id}
          <form class="edit-form" onsubmit={(e) => saveEdit(t.id, e)}>
            <label>
              <span>Name</span>
              <input bind:value={editName} required />
            </label>
            <label>
              <span>Stichworte (mit Komma getrennt)</span>
              <input bind:value={editCues} placeholder="z. B. Zahnarzt, Praxis" />
            </label>
            <div class="edit-actions">
              <button type="submit" class="fill">Sichern</button>
              <button type="button" class="quiet" onclick={() => (editingId = null)}>Abbrechen</button>
            </div>
          </form>
        {:else}
          <div class="head">
            <div>
              <div class="name">{t.name}</div>
              <div class="cues">Erkennung: {t.cues.join(", ") || "keine Stichworte"}</div>
            </div>
            <div class="row-actions">
              <button class="quiet" onclick={() => startEdit(t)}>Ändern</button>
              <button class="quiet danger" onclick={() => removeType(t)}>Löschen</button>
            </div>
          </div>
        {/if}
        <div class="marks">
          {#each t.preparations as p, i (i)}
            <span class="mark">
              <span>{p.title}</span>
              <button
                class="lead"
                class:set={p.lead !== "sameDay"}
                title="Vorlauf ändern"
                onclick={() => edit({ kind: "cycleLead", id: t.id, index: i })}
              >
                {leadLabel(p.lead)}
              </button>
              <button
                class="x"
                title="Entfernen"
                aria-label={`${p.title} entfernen`}
                onclick={() => edit({ kind: "remove", id: t.id, index: i })}
              >
                ×
              </button>
            </span>
          {/each}
        </div>
        <form class="add" onsubmit={(e) => add(t.id, e)}>
          <input placeholder="+ Vorbereitung ergänzen" bind:value={drafts[t.id]} />
        </form>
      </div>
    {/each}
  </section>

  <section>
    <h2 class="zone"><span>Katalog</span><span class="meta">{types.catalog.length} verfügbar</span></h2>
    {#each types.catalog as t (t.id)}
      <div class="type">
        <div class="head">
          <div>
            <div class="name">{t.name}</div>
            <div class="cues">{t.cues.join(", ")}</div>
          </div>
          <button class="fill" onclick={() => edit({ kind: "copy", id: t.id })}>Übernehmen</button>
        </div>
        <div class="marks">
          {#each t.preparations as p, i (i)}
            <span class="mark">
              {p.title}{#if p.lead !== "sameDay"}<span class="lead set static">{leadLabel(p.lead)}</span>{/if}
            </span>
          {/each}
        </div>
      </div>
    {:else}
      <p class="empty">Alle Katalog-Typen übernommen.</p>
    {/each}
  </section>
{/if}

<style>
  .type.sought .name {
    color: var(--sx-accent-ink);
  }
  section {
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
  .zone .meta {
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
  }
  .type {
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 8px 0 12px;
    border-bottom: 1px solid var(--sx-line);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .name {
    font-weight: 600;
  }
  .cues {
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .marks {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .mark {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    padding: 2px 6px 2px 8px;
    border-radius: var(--sx-radius-s);
    background: var(--sx-raised, var(--sx-panel));
  }
  .lead {
    border: 0;
    background: none;
    font-size: 11px;
    padding: 0 4px;
    border-radius: 4px;
    color: var(--sx-ink-3);
    cursor: pointer;
  }
  .lead.set {
    color: var(--sx-accent-ink);
  }
  .lead:not(.static):hover {
    background: var(--sx-accent-soft);
  }
  .x {
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    cursor: pointer;
    padding: 0 2px;
  }
  .x:hover {
    color: var(--sx-danger);
  }
  .add input {
    width: 100%;
    box-sizing: border-box;
    padding: 5px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 12.5px;
  }
  .fill {
    border: 0;
    padding: 5px 12px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
    font-weight: 600;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent);
  }
  .empty {
    color: var(--sx-ink-3);
  }
  .bad {
    margin: 0 0 10px;
    font-size: 13px;
    color: var(--sx-danger);
  }
  .row-actions {
    display: flex;
    gap: 6px;
    flex-shrink: 0;
  }
  .quiet {
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    font-size: 12px;
    padding: 3px 6px;
    border-radius: var(--sx-radius-s);
    cursor: pointer;
  }
  .quiet:hover {
    background: var(--sx-raised, var(--sx-panel));
    color: var(--sx-ink);
  }
  .quiet.danger:hover {
    color: var(--sx-danger);
  }
  .edit-form {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 4px;
  }
  .edit-form label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 11.5px;
    color: var(--sx-ink-2);
  }
  .edit-form input {
    width: 100%;
    box-sizing: border-box;
    padding: 5px 8px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
  }
  .edit-actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
</style>
