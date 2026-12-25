<script lang="ts">
  // *Handy verbinden*: a code the phone reads, so nobody has to type the account there. It holds the
  // password: first a warning, then it stands for two minutes, less if another window is used.
  import { onDestroy, tick } from "svelte";
  import { pairingCode } from "../backend";
  import type { Problem } from "../types";
  import { problem as problemText } from "../words";

  const SECONDS = 120;

  let step = $state<"off" | "warn" | "code">("off");
  let svg = $state("");
  let left = $state(SECONDS);
  let failed = $state("");
  let box: HTMLElement;
  let timer: ReturnType<typeof setInterval> | undefined;

  const clock = $derived(`${Math.floor(left / 60)}:${String(left % 60).padStart(2, "0")}`);

  function end(): void {
    clearInterval(timer);
    svg = "";
    step = "off";
  }

  async function show(): Promise<void> {
    failed = "";
    try {
      svg = await pairingCode();
    } catch (p) {
      failed = problemText(p as Problem);
      end();
      return;
    }
    step = "code";
    left = SECONDS;
    clearInterval(timer);
    timer = setInterval(() => {
      left -= 1;
      if (left <= 0) end();
    }, 1000);
    // code and buttons whole, or a camera sees half of it
    await tick();
    box.scrollIntoView({ block: "end" });
  }

  onDestroy(end);
</script>

<svelte:window onblur={() => step === "code" && end()} />

<section bind:this={box}>
  <h2 class="zone">Handy verbinden</h2>
  {#if step === "off"}
    <p class="quiet">Dein Handy liest einen Code von diesem Bildschirm. Danach zeigen beide dasselbe.</p>
    <div class="buttons"><button class="plain" onclick={() => (step = "warn")}>Code zeigen …</button></div>
  {:else if step === "warn"}
    <p>
      Der Code enthält das Passwort deines Kalenders. Wer ihn fotografiert, hat Zugang. Zeig ihn nur deinem eigenen
      Handy.
    </p>
    <div class="buttons">
      <button class="plain" onclick={end}>Abbrechen</button>
      <button class="fill" onclick={show}>Code zeigen</button>
    </div>
  {:else}
    <!-- made by the app itself, no foreign text in it -->
    <!-- eslint-disable-next-line svelte/no-at-html-tags -->
    <div class="code">{@html svg}</div>
    <p class="quiet">
      In Daylet am Handy: Einstellungen, Verbindungen, „Code scannen“. Der Code verschwindet in {clock}.
    </p>
    <div class="buttons"><button class="plain" onclick={end}>Ausblenden</button></div>
  {/if}
  {#if failed}<p class="bad" role="alert">{failed}</p>{/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .zone {
    margin: 0;
    font-size: 11px;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  p {
    margin: 0;
  }
  .quiet {
    color: var(--sx-ink-2);
    font-size: 12px;
  }
  .code {
    align-self: center;
  }
  .code :global(svg) {
    display: block;
    width: 300px;
    height: 300px;
    border-radius: var(--sx-radius-m);
  }
  .buttons {
    display: flex;
    gap: 8px;
  }
  button {
    padding: 6px 14px;
    border-radius: var(--sx-radius-m);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .plain {
    border: 1px solid var(--sx-line-strong);
    background: var(--sx-raised);
    color: var(--sx-ink);
  }
  .fill {
    border: 0;
    background: var(--sx-accent-fill, var(--sx-accent));
    color: var(--sx-on-accent, #fff);
  }
</style>
