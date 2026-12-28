<script lang="ts">
  // Lies over its parent panel, which must be positioned; takes no clicks.
  import { bottomDrift, topCap } from "../lib/snow";

  let { radius, size = 1, bottom = false }: { radius: number; size?: number; bottom?: boolean } = $props();

  let width = $state(0);
  const id = $props.id();
</script>

<div class="caps" aria-hidden="true" bind:clientWidth={width}>
  <svg class="top" {width} height="1">
    <defs>
      <linearGradient id="{id}-top" x1="0" x2="0" y1="0" y2="1">
        <stop offset="0" stop-color="#fff" stop-opacity="0.98" />
        <stop offset="1" stop-color="#c6daf6" stop-opacity="0.94" />
      </linearGradient>
    </defs>
    <path d={topCap(width, radius, size)} fill="url(#{id}-top)" />
  </svg>
  {#if bottom}
    <svg class="low" {width} height="1">
      <defs>
        <linearGradient id="{id}-low" x1="0" x2="0" y1="0" y2="1">
          <stop offset="0" stop-color="#f4f9ff" stop-opacity="0.84" />
          <stop offset="1" stop-color="#bad0f2" stop-opacity="0.6" />
        </linearGradient>
      </defs>
      <path d={bottomDrift(width, radius, size)} fill="url(#{id}-low)" />
    </svg>
  {/if}
</div>

<style>
  .caps {
    position: absolute;
    inset: 0;
    z-index: 2;
    pointer-events: none;
  }

  svg {
    position: absolute;
    left: 0;
    overflow: visible;
    filter: drop-shadow(0 2px 2px rgb(0 0 0 / 30%));
  }

  .top {
    top: 0;
  }

  .low {
    top: 100%;
  }
</style>
