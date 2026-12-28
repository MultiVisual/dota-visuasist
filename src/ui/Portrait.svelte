<script lang="ts">
  import { heroImage } from "../lib/api";
  import hats from "../lib/hats.json";
  import { settings } from "../lib/settings.svelte";
  import type { HeroRow } from "../lib/types";

  let { hero }: { hero: HeroRow } = $props();

  // Where each head is on its portrait: brim centre x and y, brim width (percent), tilt (degrees).
  const head = $derived((hats as Record<string, number[]>)[hero.slug]);

  let failed = $state(false);
  // New data for the same slot (refresh, rank change) retries the portrait.
  $effect(() => {
    void hero;
    failed = false;
  });
</script>

<span class="portrait">
  {#if failed}
    <span aria-hidden="true">{hero.name.slice(0, 2)}</span>
  {:else}
    <img src={heroImage(hero.slug)} alt="" loading="lazy" onerror={() => (failed = true)} />
  {/if}
  {#if settings.winter && head && !failed}
    <!-- The brim spans 19 of the drawing's 24 units. -->
    <svg
      class="hat"
      viewBox="0 0 24 20"
      aria-hidden="true"
      style="left: {head[0]}%; top: {head[1]}%; width: {(head[2] * 24) / 19}%; --tilt: {head[3]}deg"
    >
      <path d="M3 15 C6 6 12 2 19 3 C16 5 18 10 19 15 Z" fill="#d62230" />
      <rect x="2" y="13.5" width="19" height="4.5" rx="2.25" fill="#fff" />
      <circle cx="19.5" cy="4" r="3" fill="#fff" />
    </svg>
  {/if}
</span>

<style>
  .hat {
    position: absolute;
    overflow: visible;
    /* Turns around the middle of the brim, which sits on the point given above. */
    transform: translate(-48%, -79%) rotate(var(--tilt));
    transform-origin: 48% 79%;
    pointer-events: none;
  }

  .portrait {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: var(--raised);
    color: var(--muted);
    font-size: 11px;
    font-weight: 600;
  }

  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
