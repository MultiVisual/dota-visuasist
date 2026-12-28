<script lang="ts">
  // The garland of the MultiVisual style along the top of its parent; takes no clicks.
  const COLORS = ["#ff4650", "#ffc846", "#5ae678", "#5aaaff", "#ff78dc"];
  const BULB = 52;
  const SAG = 7;

  let width = $state(0);
  const spans = $derived(Math.max(1, Math.round(width / 260)));
  const span = $derived(width / spans);
  const wire = $derived(
    `M0,2` + Array.from({ length: spans }, (_, i) => `Q${(i + 0.5) * span},${2 + SAG * 2} ${(i + 1) * span},2`).join(""),
  );
  const bulbs = $derived(
    Array.from({ length: Math.floor(width / BULB) }, (_, i) => {
      const x = (i + 0.5) * BULB;
      const q = (x % span) / span;
      return { x, y: 2 + SAG * 4 * q * (1 - q) + 5, color: COLORS[i % COLORS.length], delay: (i * 1.3) % 2.6 };
    }),
  );
</script>

<div class="garland" aria-hidden="true" bind:clientWidth={width}>
  <svg {width} height="32">
    <path d={wire} />
    {#each bulbs as b (b.x)}
      <circle cx={b.x} cy={b.y} r="3.6" fill={b.color} style="color: {b.color}; animation-delay: -{b.delay}s" />
    {/each}
  </svg>
</div>

<style>
  .garland {
    position: absolute;
    inset: 0 0 auto;
    z-index: 1;
    height: 32px;
    pointer-events: none;
  }

  svg {
    display: block;
    overflow: visible;
  }

  path {
    fill: none;
    stroke: rgb(18 70 40 / 90%);
    stroke-width: 2;
  }

  circle {
    filter: drop-shadow(0 0 5px currentcolor);
    animation: blink 2.6s ease-in-out infinite;
  }

  @keyframes blink {
    50% {
      opacity: 0.35;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    circle {
      animation: none;
    }
  }
</style>
