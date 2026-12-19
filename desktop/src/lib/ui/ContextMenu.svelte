<script lang="ts" module>
  /** One entry of a context menu; `null` draws a line. */
  export type MenuItem = { label: string; keys?: string; act: () => void; quiet?: boolean } | null;
</script>

<script lang="ts">
  // The menu of the right mouse button (or the menu key) on a row: the same actions as the buttons that
  // appear on hover, and the ones that have no room there. Closes on Esc, a click elsewhere, scrolling
  // or a choice; ↑/↓ and Enter choose with the keyboard.
  import { onMount } from "svelte";

  let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } = $props();

  let menu: HTMLElement;
  let left = $state(0);
  let top = $state(0);

  onMount(() => {
    // inside the window, also at its right and lower edge
    const r = menu.getBoundingClientRect();
    left = Math.max(4, Math.min(x, window.innerWidth - r.width - 4));
    top = Math.max(4, Math.min(y, window.innerHeight - r.height - 4));
    menu.querySelector<HTMLButtonElement>("button")?.focus();
    const away = (e: Event) => {
      if (!menu.contains(e.target as Node)) onclose();
    };
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("wheel", onclose, { passive: true });
    window.addEventListener("blur", onclose);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("wheel", onclose);
      window.removeEventListener("blur", onclose);
    };
  });

  function onkeydown(e: KeyboardEvent): void {
    const all = [...menu.querySelectorAll<HTMLButtonElement>("button")];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === "Escape") {
      e.stopPropagation();
      onclose();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      e.stopPropagation();
      const next = (at + (e.key === "ArrowDown" ? 1 : -1) + all.length) % all.length;
      all[next]?.focus();
    } else if (e.key === "Tab") {
      e.preventDefault();
    }
  }

  function choose(item: Exclude<MenuItem, null>): void {
    onclose();
    item.act();
  }
</script>

<div
  class="menu"
  role="menu"
  tabindex="-1"
  bind:this={menu}
  style:left={`${left}px`}
  style:top={`${top}px`}
  {onkeydown}
>
  {#each items as item, i (i)}
    {#if item}
      <button role="menuitem" class:quiet={item.quiet} onclick={() => choose(item)}>
        <span>{item.label}</span>
        {#if item.keys}<span class="keys">{item.keys}</span>{/if}
      </button>
    {:else}
      <hr />
    {/if}
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    z-index: 40;
    min-width: 210px;
    display: flex;
    flex-direction: column;
    padding: 4px;
    background: var(--sx-overlay, var(--sx-raised));
    border: 1px solid var(--sx-overlay-line, var(--sx-line));
    border-radius: var(--sx-radius-l);
    box-shadow: var(--sx-shadow-2);
    outline: none;
  }
  button {
    display: flex;
    justify-content: space-between;
    gap: 18px;
    padding: 7px 10px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-m);
    text-align: left;
    white-space: nowrap;
    cursor: pointer;
  }
  button:hover,
  button:focus-visible {
    background: var(--sx-overlay-hover, var(--sx-hover));
    outline: none;
  }
  .quiet {
    color: var(--sx-ink-2);
  }
  .keys {
    color: var(--sx-ink-3);
    font-size: 12px;
  }
  hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid var(--sx-line);
  }
</style>
