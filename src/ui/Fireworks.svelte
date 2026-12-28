<script lang="ts">
  // One volley per streak step, drawn with CSS only.
  let { count }: { count: number } = $props();

  const COLORS = ["#ff4650", "#ffc846", "#5ae678", "#5aaaff", "#ff78dc"];
  const bursts = $derived(
    Array.from({ length: count }, (_, i) => ({ left: ((i + 0.5) / count) * 100, color: COLORS[i % COLORS.length], delay: i * 0.18 })),
  );
</script>

<div class="sky" aria-hidden="true">
  {#each bursts as burst (burst.left)}
    <span class="burst" style="left: {burst.left}%; color: {burst.color}">
      {#each { length: 14 } as _, ray}
        <i style="--angle: {(ray * 360) / 14}deg; animation-delay: {burst.delay}s"></i>
      {/each}
    </span>
  {/each}
</div>

<style>
  .sky {
    position: relative;
    height: 96px;
  }

  .burst {
    position: absolute;
    top: 48px;
  }

  i {
    position: absolute;
    width: 4px;
    height: 10px;
    border-radius: 2px;
    background: currentcolor;
    box-shadow: 0 0 8px currentcolor;
    opacity: 0;
    animation: fly 1.3s ease-out 2;
  }

  @keyframes fly {
    0% {
      opacity: 1;
      transform: rotate(var(--angle)) translateY(0) scaleY(0.3);
    }

    100% {
      opacity: 0;
      transform: rotate(var(--angle)) translateY(-44px) scaleY(1);
    }
  }
</style>
