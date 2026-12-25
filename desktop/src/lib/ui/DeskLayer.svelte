<script lang="ts">
  // What lies over a window: the note at the bottom with its way back, and the sheet of an event.
  import { intendPreparation, togglePreparation } from "../backend";
  import type { Desk } from "../desk.svelte";
  import EventSheet from "./EventSheet.svelte";
  import PrepSheet from "./PrepSheet.svelte";

  let {
    desk,
    today,
    onshow,
    onchanged,
  }: {
    desk: Desk;
    today: string;
    /** The day an event was written to comes into view. */
    onshow: (date: string) => void;
    onchanged: () => void;
  } = $props();

  const toast = $derived(desk.toast);
  const sheet = $derived(desk.sheet);
  const prep = $derived(desk.prep);
</script>

{#if toast}
  <div
    class="toast"
    role="status"
    onpointerenter={() => desk.keepToast(true)}
    onpointerleave={() => desk.keepToast(false)}
  >
    <span>{toast.text}</span>
    {#if toast.undo}<button
        onclick={toast.undo}
        title={toast.action === "Rückgängig" ? "Rückgängig (Strg+Z)" : undefined}
      >
        {toast.action}
      </button>{/if}
  </div>
{/if}

{#if sheet}
  {#key sheet}
    <EventSheet
      event={sheet.event}
      newOn={sheet.newOn}
      newAt={sheet.newAt}
      first={sheet.first}
      resume={sheet.resume}
      {today}
      onclose={desk.closed}
      ondone={desk.written}
      {onshow}
      {onchanged}
      changes={desk.changes}
      onprep={desk.openPrep}
    />
  {/key}
{/if}

{#if prep}
  {#key prep.id}
    <PrepSheet
      {prep}
      {today}
      ontoggle={() => void desk.changePrep(togglePreparation)}
      onchange={(c) => void desk.renameOrLead(c)}
      onintend={(date) => void desk.changePrep((id) => intendPreparation(id, date))}
      onremove={() => void desk.removePrep()}
      onevent={sheet
        ? undefined
        : () => {
            desk.prep = null;
            desk.openEvent({ ...prep, title: prep.event });
          }}
      onclose={() => (desk.prep = null)}
    />
  {/key}
{/if}

<style>
  .toast {
    position: absolute;
    left: 50%;
    bottom: 40px;
    z-index: 20;
    transform: translateX(-50%);
    display: flex;
    gap: 14px;
    align-items: center;
    padding: 8px 14px;
    border-radius: var(--sx-radius-l);
    background: var(--sx-inv, var(--sx-ink));
    color: var(--sx-on-inv, var(--sx-bg));
    box-shadow: var(--sx-shadow-2);
    white-space: nowrap;
  }
  .toast button {
    border: 0;
    background: none;
    color: var(--sx-accent-inv, var(--sx-accent));
    font-weight: 700;
    cursor: pointer;
  }
</style>
