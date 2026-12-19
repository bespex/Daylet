<script lang="ts">
  // A time to type, as the desktop allows it: "1430", "14:30" or "9" are taken on Enter or when the
  // field is left; ↑/↓ and the mouse wheel move it by 15 minutes (Shift: an hour). The phone opens
  // its clock instead.
  import { clockOf, minuteOf } from "../words";

  let {
    value,
    label,
    disabled = false,
    onpick,
  }: { value: string; label: string; disabled?: boolean; onpick: (hhmm: string) => void } = $props();

  let typed = $state<string | null>(null);

  /** "930" → "09:30", "9" → "09:00", "14.5" → null. */
  function read(s: string): string | null {
    const t = s.trim().replace(".", ":");
    const m = /^(\d{1,2})(?::?(\d{2}))?$/.exec(t);
    if (!m) return null;
    const h = Number(m[1]);
    const min = Number(m[2] ?? 0);
    if (h > 23 || min > 59) return null;
    return clockOf(h * 60 + min);
  }

  function take(): void {
    if (typed === null) return;
    const t = read(typed);
    typed = null;
    if (t && t !== value) onpick(t);
  }

  function by(minutes: number): void {
    const now = minuteOf(read(typed ?? value) ?? value);
    const grid = Math.abs(minutes);
    const next =
      now % grid === 0 ? now + minutes : minutes > 0 ? Math.ceil(now / grid) * grid : Math.floor(now / grid) * grid;
    typed = null;
    onpick(clockOf(Math.min(Math.max(next, 0), 24 * 60 - 15)));
  }

  function onkeydown(e: KeyboardEvent): void {
    const step = e.shiftKey ? 60 : 15;
    if (e.key === "ArrowUp") by(step);
    else if (e.key === "ArrowDown") by(-step);
    else if (e.key === "Enter") {
      take();
      return;
    } else if (e.key === "Escape" && typed !== null) typed = null;
    else return;
    e.preventDefault();
    e.stopPropagation();
  }

  let wheelUntil = 0;
  function onwheel(e: WheelEvent): void {
    if (disabled || document.activeElement !== e.currentTarget) return;
    e.preventDefault();
    const now = performance.now();
    if (now < wheelUntil || Math.abs(e.deltaY) < 2) return;
    wheelUntil = now + 60;
    by(e.deltaY < 0 ? 15 : -15);
  }
</script>

<input
  class="time"
  class:bad={typed !== null && read(typed) === null}
  value={typed ?? value}
  aria-label={label}
  title={`${label}: tippen, ↑/↓ oder Mausrad (Shift: Stunde)`}
  inputmode="numeric"
  maxlength="5"
  {disabled}
  oninput={(e) => (typed = (e.target as HTMLInputElement).value)}
  onblur={take}
  onfocus={(e) => (e.target as HTMLInputElement).select()}
  {onkeydown}
  {onwheel}
/>

<style>
  .time {
    width: 4.2em;
    padding: 5px 6px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field);
    color: var(--sx-ink);
    font: inherit;
    font-size: 17px;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .time:hover:not(:disabled) {
    border-color: var(--sx-line-strong);
  }
  .time:focus {
    outline: none;
    border-color: var(--sx-accent);
    box-shadow: 0 0 0 2px var(--sx-accent-soft);
  }
  .time:disabled {
    background: none;
    border-color: transparent;
    color: var(--sx-ink-2);
  }
  .bad {
    border-color: var(--sx-danger);
  }
</style>
