<script lang="ts">
  // The player's numbers against players of the chosen rank on the same hero.
  import { fill, t } from "../lib/i18n.svelte";
  import { settings } from "../lib/settings.svelte";
  import { reach, stats, triangle, type Stat } from "../lib/stats";
  import type { GameView, Mark } from "../lib/types";

  let { game, marks, worth }: { game: GameView; marks: Partial<Record<string, Mark>>; worth: number } = $props();

  const list = $derived(stats(game, marks));
  // Farm, experience and fights: the three corners of the chart.
  const corners = $derived(
    (["gpm", "xpm", "fight"] as const).map((key) => list.find((s) => s.key === key)),
  );
  const shape = (of: (s: Stat) => number) =>
    triangle(corners.map((s) => (s ? reach(of(s), s.goal) : 0)) as [number, number, number], 60, 46, 34);

  const short = (s: Stat, value: number) =>
    s.key === "gpm" || s.key === "xpm" ? String(Math.round(value)) : value.toFixed(s.key === "lh" ? 1 : 2);
</script>

<div class="worth">
  <span>{t("stWorth")}</span>
  <strong>{worth + game.gold}</strong>
</div>

{#if list.length}
  <p class="muted">{fill("stAgainst", { rank: settings.bracket === "all" ? t("stAllRanks") : settings.bracket })}</p>
  {#if corners.every((c) => c)}
    <svg viewBox="0 0 120 80" role="img" aria-label={t("stTitle")}>
      <polygon class="goal" points={triangle([1, 1, 1], 60, 46, 34)} />
      <polygon class="median" points={shape((s) => s.median)} />
      <polygon class="you" points={shape((s) => s.value)} />
      <text x="60" y="8">{t("st_gpm")}</text>
      <text x="100" y="72">{t("st_xpm")}</text>
      <text x="20" y="72">{t("st_fight")}</text>
    </svg>
  {/if}
  <div class="table">
    <span></span><span>{t("stYou")}</span><span>{t("stMedian")}</span><span>{t("stGoal")}</span>
    {#each list as s (s.key)}
      <span class="name">
        <i class={s.good ? "up" : "down"}>{s.good ? "▲" : "▼"}</i>{t(`st_${s.key}`)}
      </span>
      <strong class={s.good ? "up" : "down"}>{short(s, s.value)}</strong>
      <span>{short(s, s.median)}</span>
      <span class="aim">{short(s, s.goal)}</span>
    {/each}
  </div>
{/if}

<style>
  .worth {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
  }

  .worth strong,
  .table {
    font-family: var(--mono);
  }

  .worth strong {
    color: var(--gold);
  }

  .muted {
    color: var(--muted);
    font-size: 11px;
    text-align: center;
  }

  svg {
    width: 108px;
    height: 72px;
    align-self: center;
    flex: none;
  }

  polygon {
    stroke-linejoin: round;
  }

  .goal {
    fill: rgb(255 255 255 / 6%);
    stroke: rgb(255 255 255 / 45%);
  }

  .median {
    fill: none;
    stroke: var(--muted);
    stroke-dasharray: 3 2;
  }

  .you {
    fill: color-mix(in srgb, var(--red) 45%, transparent);
    stroke: var(--gold);
    stroke-width: 1.6;
  }

  text {
    fill: var(--muted);
    font-size: 8px;
    text-anchor: middle;
  }

  .table {
    display: grid;
    grid-template-columns: 1fr repeat(3, 48px);
    gap: 0 var(--s1);
    font-size: 11px;
    line-height: 14px;
    text-align: right;
  }

  .name {
    font-family: "Inter", sans-serif;
    text-align: left;
  }

  i {
    margin-right: var(--s1);
    font-style: normal;
  }

  .up {
    color: var(--good);
  }

  .down {
    color: var(--bad);
  }

  .aim {
    color: var(--gold);
  }
</style>
