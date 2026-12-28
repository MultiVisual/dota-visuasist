<script lang="ts">
  import { errorKind, getTierList } from "../lib/api";
  import { t } from "../lib/i18n.svelte";
  import { saveSettings, settings } from "../lib/settings.svelte";
  import { build, catalog, heroById } from "../lib/store.svelte";
  import { POSITIONS, type ErrorKind, type Position, type TierRow } from "../lib/types";
  import Portrait from "./Portrait.svelte";
  import RankSelect from "./RankSelect.svelte";
  import Segmented from "./Segmented.svelte";

  let rows = $state.raw<TierRow[] | null>(null);
  let error = $state<ErrorKind | null>(null);
  let request = 0;

  $effect(() => {
    const position = settings.position;
    const bracket = settings.bracket;
    void catalog.heroes;
    const current = ++request;
    rows = null;
    error = null;
    getTierList(position, bracket).then(
      (value) => {
        if (current === request) rows = value;
      },
      (e) => {
        if (current === request) error = errorKind(e);
      },
    );
  });

  const signed = (v: number) => `${v > 0 ? "+" : ""}${v.toFixed(1)}`;
  const arrow = (v: number | null) => (v === null || Math.abs(v) < 0.05 ? "" : v > 0 ? "▲" : "▼");
</script>

<div class="controls">
  <Segmented
    label={t("position")}
    options={POSITIONS.map((p) => ({ value: String(p), label: t(`pos${p}`) }))}
    value={String(settings.position)}
    onchange={(v) => {
      settings.position = Number(v) as Position;
      saveSettings();
    }}
  />
  <RankSelect />
</div>

<div class="list">
  <p>{t("tierNote")} {t("trendNote")}</p>
  {#if error}
    <p role="status">{t(`error_${error}`)}</p>
  {:else if !rows}
    <p>{t("loading")}</p>
  {:else if rows.length === 0}
    <p>{t("noRankData")}</p>
  {:else}
    {#each ["S", "A", "B", "C", "D"] as const as tier (tier)}
      <div class="tier">
        <span class="letter" data-tier={tier}>{tier}</span>
        <div class="heroes">
          {#each rows.filter((r) => r.tier === tier) as row (row.id)}
            {const hero = $derived(heroById(row.id))}
            {#if hero}
              <button type="button" title={hero.name} onclick={() => (build.hero = row.id)}>
                <span class="image"><Portrait {hero} /></span>
                <span class="name ellipsis">{hero.name}</span>
                <span class="stat">
                  {row.winRate.toFixed(1)}%
                  <span class={row.winTrend && row.winTrend > 0 ? "up" : "down"}>{arrow(row.winTrend)}</span>
                </span>
                <span class="stat muted">
                  {row.pickRate.toFixed(1)}%
                  <span class={row.pickTrend && row.pickTrend > 0 ? "up" : "down"}>{arrow(row.pickTrend)}</span>
                </span>
                {#if row.sincePatch !== null}
                  <span class="stat muted" title={t("sincePatch")}>Δ {signed(row.sincePatch)}</span>
                {/if}
              </button>
            {/if}
          {/each}
        </div>
      </div>
    {/each}
  {/if}
</div>

<style>
  p {
    padding: 0 var(--s4);
    text-align: center;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--s2);
    padding: 0 var(--s4) var(--s2);
    justify-content: center;
  }

  .list {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--s2);
    min-height: 0;
    overflow-y: auto;
    padding: 0 var(--s4) var(--s3);
  }

  p {
    color: var(--muted);
    font-size: 12px;
  }

  .tier {
    display: flex;
    flex: none;
    gap: var(--s2);
  }

  .letter {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: var(--control);
    border-radius: var(--radius);
    background: var(--raised);
    font-size: 15px;
    font-weight: 600;
  }

  .letter[data-tier="S"] {
    background: var(--grad-accent);
    color: var(--ink);
  }

  .letter[data-tier="A"] {
    background: var(--gold);
    color: var(--bg);
  }

  .heroes {
    display: grid;
    flex: 1;
    grid-template-columns: repeat(auto-fill, minmax(104px, 1fr));
    gap: var(--s2);
    min-width: 0;
  }

  button {
    display: flex;
    flex-direction: column;
    align-items: center;
    min-width: 0;
    padding: 0 0 var(--s1);
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--radius);
    background: var(--card);
    cursor: pointer;
  }

  button:hover {
    border-color: var(--gold);
  }

  .image {
    display: flex;
    width: 100%;
  }

  .name {
    max-width: 100%;
    padding: var(--s1) var(--s1) 0;
    font-size: 12px;
  }

  .stat {
    font-family: var(--mono);
    font-size: 11px;
  }

  .muted {
    color: var(--muted);
  }

  .up {
    color: var(--good);
  }

  .down {
    color: var(--bad);
  }
</style>
