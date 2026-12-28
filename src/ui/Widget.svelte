<script lang="ts">
  // One movable block of the overlay. In edit mode it is dragged and resized.
  import type { Snippet } from "svelte";
  import { t } from "../lib/i18n.svelte";
  import { MAX_SCALE, MIN_SCALE, type WidgetId } from "../lib/layout";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { overlay } from "../lib/store.svelte";
  import { frost, icicles } from "../lib/ice";
  import SnowCaps from "./SnowCaps.svelte";


  let { id, children, alert = false }: { id: WidgetId; children: Snippet; alert?: boolean } = $props();

  const place = $derived(settings.layout[id]);
  // The draft list has a name, a risk, two faces and a score in one row.
  const WIDTH = $derived(id === "draft" ? 320 : 232);
  const editing = $derived(overlay.clickable);

  let grab: { x: number; y: number } | null = null;
  let innerWidth = $state(1280);
  let innerHeight = $state(800);
  let height = $state(0);
  // Sized for an 800 px high screen and scaled with it, so the widgets keep their share of it.
  const scale = $derived(place.s * Math.min(1.5, Math.max(0.72, innerHeight / 800)));

  function down(e: PointerEvent) {
    if (!editing || (e.target as Element).closest("button")) return;
    const box = (e.currentTarget as HTMLElement).getBoundingClientRect();
    grab = { x: e.clientX - box.left, y: e.clientY - box.top };
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }

  function move(e: PointerEvent) {
    if (!grab) return;
    const x = (e.clientX - grab.x) / innerWidth;
    const y = (e.clientY - grab.y) / innerHeight;
    settings.layout[id] = { ...place, x: Math.min(0.95, Math.max(0, x)), y: Math.min(0.95, Math.max(0, y)) };
  }

  function up() {
    if (!grab) return;
    grab = null;
    saveSettings();
  }

  function resize(step: number) {
    const s = Math.min(MAX_SCALE, Math.max(MIN_SCALE, Math.round((place.s + step) * 10) / 10));
    settings.layout[id] = { ...place, s };
    saveSettings();
  }

  function hide() {
    settings.layout[id] = { ...place, on: false };
    saveSettings();
  }
</script>

<svelte:window bind:innerWidth bind:innerHeight />

{#if place.on}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class={["widget", settings.skin, { editing, alert }]}
    style="width: {WIDTH}px; left: min({place.x * 100}%, calc(100% - {WIDTH * scale + 8}px));
      top: min({place.y * 100}%, calc(100% - {height * scale + 8}px)); transform: scale({scale})"
    bind:offsetHeight={height}
    onpointerdown={down}
    onpointermove={move}
    onpointerup={up}
    onpointercancel={up}
  >
    {#if settings.winter || settings.skin === "winter"}<SnowCaps radius={14} size={0.55} />{/if}
    {#if settings.skin === "winter"}
      <svg class="frost" viewBox="0 -30 30 30" aria-hidden="true"><path d={frost(1)} /></svg>
      <svg class="frost right" viewBox="-30 -30 30 30" aria-hidden="true"><path d={frost(-1)} /></svg>
      <svg class="icicles" width={WIDTH} height="1" aria-hidden="true"><path d={icicles(WIDTH, 14)} /></svg>
    {/if}
    {#if settings.skin === "glass"}<span class="glint" aria-hidden="true"></span>{/if}
    {#if editing}
      <div class="tools">
        <span class="ellipsis">{t(`w_${id}`)}</span>
        <button type="button" aria-label={t("smaller")} title={t("smaller")} onclick={() => resize(-0.1)}>−</button>
        <button type="button" aria-label={t("bigger")} title={t("bigger")} onclick={() => resize(0.1)}>+</button>
        <button type="button" aria-label={t("hide")} title={t("hide")} onclick={hide}>✕</button>
      </div>
    {/if}
    {@render children()}
  </div>
{/if}

<style>
  .widget {
    position: absolute;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--s2);
    border-radius: 14px;
    background: var(--glass-panel);
    box-shadow: var(--rim-card);
    transform-origin: top left;
    line-height: 15px;
  }

  .winter {
    background: linear-gradient(rgb(38 78 116 / 92%), rgb(20 54 90 / 94%));
    box-shadow:
      var(--rim-card),
      inset 0 0 0 1.6px rgb(196 230 255 / 82%),
      0 6px 16px rgb(0 0 0 / 31%);
    --gold: #c4e6ff;
    --muted: #b9cfe6;
  }

  .glass {
    background: linear-gradient(rgb(62 64 78 / 88%), rgb(22 24 34 / 82%) 55%, rgb(52 26 44 / 90%));
    --gold: #fff;
  }

  .cyber {
    border-radius: 0 0 16px 0;
    corner-shape: bevel;
    background:
      repeating-linear-gradient(transparent 0 11px, rgb(0 229 255 / 7%) 11px 12px),
      rgb(9 10 15 / 92%);
    box-shadow:
      inset 4px 0 0 #fcee0a,
      inset 0 0 0 1.2px rgb(0 229 255 / 60%);
    --gold: #fcee0a;
    --muted: #8fd8e0;
  }

  .gold {
    border-radius: 6px;
    background: linear-gradient(rgb(40 33 22 / 93%), rgb(18 15 11 / 95%));
    box-shadow:
      inset 0 0 0 2px #d9ae52,
      inset 0 0 0 5px rgb(18 15 11),
      inset 0 0 0 6px rgb(217 174 82 / 40%);
    padding: var(--s3);
    --gold: #f5d68c;
  }

  .frost {
    position: absolute;
    bottom: 6px;
    left: 8px;
    width: 30px;
    height: 30px;
    overflow: visible;
    pointer-events: none;
  }

  .frost.right {
    right: 8px;
    left: auto;
  }

  .frost path {
    fill: none;
    stroke: rgb(196 230 255 / 24%);
  }

  .icicles {
    position: absolute;
    top: 100%;
    left: 0;
    overflow: visible;
    pointer-events: none;
    fill: rgb(214 236 255 / 88%);
  }

  /* A highlight drifting slowly along the top edge. */
  .glint {
    position: absolute;
    top: 2px;
    left: 14px;
    width: 92px;
    height: 3px;
    border-radius: 2px;
    background: linear-gradient(90deg, transparent, rgb(255 255 255 / 50%), transparent);
    animation: drift 8s ease-in-out infinite alternate;
    pointer-events: none;
  }

  @keyframes drift {
    to {
      transform: translateX(112px);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .glint {
      animation: none;
    }
  }

  .editing {
    cursor: move;
    outline: 1.5px dashed var(--gold);
    touch-action: none;
  }

  .alert {
    box-shadow:
      var(--rim-card),
      inset 0 0 0 1.5px var(--bad);
  }

  .tools {
    display: flex;
    align-items: center;
    gap: var(--s1);
    color: var(--gold);
    font-size: 11px;
  }

  .tools span {
    flex: 1;
  }

  .tools button {
    width: 22px;
    height: 20px;
    padding: 0;
    border: 0;
    border-radius: var(--pill);
    background: rgb(255 255 255 / 16%);
    cursor: pointer;
  }
</style>
