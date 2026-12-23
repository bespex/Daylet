<script lang="ts">
  // The glasses: Spex, the AI of the Spexlets, opens its window on this event or day. Only there if an AI is
  // set up in Spex.
  import { spexAbout } from "../backend";
  import { spex, startSpex } from "../spex.svelte";

  let { kind, id, title }: { kind: "event" | "day"; id: string; title: string } = $props();

  let failed = $state(false);
  startSpex();

  async function ask(): Promise<void> {
    failed = false;
    await spexAbout(kind, id, title).catch(() => (failed = true));
  }

  const tip = $derived(
    failed ? "Spex antwortet nicht" : kind === "day" ? "Spex zu diesem Tag fragen" : "Spex zu diesem Termin fragen",
  );
</script>

{#if spex.ready}
  <button class:failed title={tip} aria-label={tip} onclick={ask}>
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <circle cx="6.5" cy="13" r="3.8" /><circle cx="17.5" cy="13" r="3.8" /><path d="M10.3 12.4q1.7-1.5 3.4 0" />
    </svg>
  </button>
{/if}

<style>
  button {
    flex: none;
    width: 32px;
    height: 32px;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    color: var(--sx-ai);
    cursor: pointer;
  }
  button:hover {
    background: var(--sx-hover);
  }
  button.failed {
    color: var(--sx-danger);
  }
  svg {
    width: 20px;
    height: 20px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.9;
    stroke-linecap: round;
  }
</style>
