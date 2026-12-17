<script lang="ts">
  // The logo of the app, as in Tasqlet and Maillet (kit/docs/bedienkonzept/KONZEPT.md 3.1): before the
  // name the sign of what a click does, in the accent of the theme: the magnifier opens the search, on
  // a sub-view an angle leads back. The stroke underlines "DAY". The name stands at the same place
  // either way, so the head does not move between views. The name is a path drawn with
  // kit/tools/logo-paths.py's method (Noto Sans Regular, size 56, spacing 9); the stroke runs from
  // the left edge of "D" to the right edge of "Y", inset by half its width.
  let { back = false, label, onclick }: { back?: boolean; label: string; onclick?: () => void } = $props();
</script>

<button class="logo" title={label} aria-label={`Daylet, ${label}`} {onclick}>
  <svg viewBox="0 0 372 112" aria-hidden="true">
    <g class="mark">
      {#if back}
        <path d="M62 22L33 51L62 80" />
      {:else}
        <circle cx="34" cy="45" r="23" />
        <path d="M50.3 61.3L66 77" />
      {/if}
      <path d="M84.7 80H199.1" />
    </g>
    <path
      class="name"
      transform="translate(68 0)"
      d="M45.46 43.62Q45.46 53.75 39.95 58.88Q34.43 64 24.58 64H13.43V24.02H25.75Q31.8 24.02 36.22 26.26Q40.65 28.5 43.06 32.84Q45.46 37.18 45.46 43.62ZM40.14 43.78Q40.14 35.78 36.2 32.05Q32.25 28.33 25.02 28.33H18.47V59.69H23.9Q40.14 59.69 40.14 43.78ZM88.4 64 83.58 51.62H67.74L62.98 64H57.88L73.5 23.85H78.04L93.61 64ZM77.59 35.05Q77.42 34.6 77.03 33.42Q76.64 32.25 76.28 30.99Q75.91 29.73 75.69 29.06Q75.3 30.79 74.79 32.44Q74.29 34.1 73.95 35.05L69.42 47.14H82.07ZM118.51 43.67 128.93 24.02H134.36L121.03 48.49V64H115.99V48.71L102.66 24.02H108.15ZM148.79 64V24.02H153.83V59.52H171.3V64ZM209.48 64H187.14V24.02H209.48V28.44H192.18V40.93H208.47V45.3H192.18V59.58H209.48ZM239.93 64H234.89V28.44H222.4V24.02H252.36V28.44H239.93Z"
    />
  </svg>
</button>

<style>
  .logo {
    flex: none;
    display: grid;
    place-items: center;
    min-height: 40px;
    padding: 0 4px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-l);
    cursor: pointer;
  }
  .logo:hover {
    background: var(--sx-hover);
  }
  svg {
    display: block;
    height: 32px;
    width: auto;
    aspect-ratio: 372 / 112;
    /* The drawing has its stroke below the name: level the name with what stands beside it. */
    transform: translateY(2px);
  }
  .name {
    fill: var(--sx-ink);
  }
  .mark {
    fill: none;
    stroke: var(--sx-accent);
    stroke-width: 6.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
